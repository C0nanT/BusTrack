use std::collections::{BTreeMap, HashMap};

use laravel::db::{self, Condition, col};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp};
use serde::{Deserialize, Serialize};

use crate::models::{Network, Prediction, SourceRequest, Stop};
use crate::services::mobilibus::TIMEZONE;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PassageStatus {
    Passed,
    NotPassed,
    NoData,
}

/// Who settled the passage: the automatic detection or the user.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PassageOrigin {
    Gps,
    Manual,
}

/// The outcome of one trip at a stop on one service day.
#[model]
pub struct Passage {
    pub id: i64,
    pub stop_id: i64,
    #[default]
    pub network: Network,
    pub trip_feed_id: String,
    pub route_short_name: String,
    pub operating_on: Date,
    pub scheduled_at: Option<Timestamp>,
    pub status: PassageStatus,
    pub passed_at: Option<Timestamp>,
    pub origin: PassageOrigin,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub stop: BelongsTo<Stop>,
}

/// How long after its timetable time a trip nobody saw live counts as having no data.
const NO_DATA_AFTER_MINUTES: i64 = 30;
/// Far enough back to settle trips left open at the end of Friday's window on Monday.
const LOOKBACK_DAYS: i64 = 4;

/// A trip within its network: the feed id only identifies it there.
type TripKey<'a> = (Network, &'a str, Date);

/// What the observations of one trip prove. Detection is never sure a bus did not pass,
/// so there is deliberately no verdict for `NotPassed`.
#[derive(Debug, PartialEq)]
enum Verdict {
    Passed(Timestamp),
    NoData,
}

/// The scheduled trip a passage is about.
pub struct TripRef {
    pub network: Network,
    pub trip_feed_id: String,
    pub route_short_name: String,
    pub operating_on: Date,
    pub scheduled_at: Option<Timestamp>,
}

impl Passage {
    /// Records the user's word on a trip, replacing the earlier manual record of it. A GPS record of
    /// the same trip stays beside it, except a "no data" one, which the manual record supersedes.
    pub async fn record_manual(
        stop: &Stop,
        trip: TripRef,
        status: PassageStatus,
        passed_at: Option<Timestamp>,
    ) -> laravel::Result<Passage> {
        let of_trip = || Passage::of_trip(stop, trip.network, &trip.trip_feed_id, trip.operating_on);
        Passage::query()
            .filter(of_trip())
            .filter(Passage::origin.eq(PassageOrigin::Gps))
            .filter(Passage::status.eq(PassageStatus::NoData))
            .delete()
            .await?;

        let existing = Passage::query()
            .filter(of_trip())
            .filter(Passage::origin.eq(PassageOrigin::Manual))
            .first()
            .await?;

        match existing {
            Some(mut passage) => {
                update!(passage { status, passed_at }).await?;
                Ok(passage)
            }
            None => Ok(create!(Passage {
                stop: stop,
                network: trip.network,
                trip_feed_id: trip.trip_feed_id,
                route_short_name: trip.route_short_name,
                operating_on: trip.operating_on,
                scheduled_at: trip.scheduled_at,
                status,
                passed_at,
                origin: PassageOrigin::Manual,
            })
            .await?),
        }
    }

    pub fn of_trip(stop: &Stop, network: Network, trip_feed_id: &str, operating_on: Date) -> Condition {
        Passage::stop_id.eq(stop.id)
            & Passage::network.eq(network)
            & Passage::trip_feed_id.eq(trip_feed_id)
            & Passage::operating_on.eq(operating_on)
    }

    /// Settles the stop's trips from the predictions recorded so far. Trips the GPS already saw pass are left out.
    pub async fn detect(stop: &Stop) -> laravel::Result<()> {
        let now = laravel::now().in_tz(TIMEZONE)?;
        let since = now.minus(LOOKBACK_DAYS.days());
        let passed = db::table("passages")
            .filter(col("passages.stop_id").eq(col("predictions.stop_id")))
            .filter(col("passages.network").eq(col("predictions.network")))
            .filter(col("passages.trip_feed_id").eq(col("predictions.trip_feed_id")))
            .filter(col("passages.operating_on").eq(col("predictions.operating_on")))
            .filter(col("passages.origin").eq(PassageOrigin::Gps))
            .filter(col("passages.status").eq(PassageStatus::Passed));
        let predictions = Prediction::query()
            .filter(Prediction::stop_id.eq(stop.id))
            .filter(Prediction::observed_at.ge(since.timestamp()))
            .filter(Prediction::operating_on.is_not_null())
            .filter(!db::exists(passed))
            .order_by(Prediction::observed_at.asc())
            .order_by(Prediction::id.asc())
            .get()
            .await?;
        let passages = Passage::query()
            .filter(Passage::stop_id.eq(stop.id))
            .filter(Passage::operating_on.ge(since.date().yesterday()?))
            .get()
            .await?;
        let mut latest = HashMap::new();
        for network in stop.networks() {
            latest.insert(network, SourceRequest::latest_success_for(stop, network).await?);
        }

        let mut trips: BTreeMap<TripKey, Vec<&Prediction>> = BTreeMap::new();
        for prediction in &predictions {
            if let Some(operating_on) = prediction.operating_on {
                trips
                    .entry((prediction.network, prediction.trip_feed_id.as_str(), operating_on))
                    .or_default()
                    .push(prediction);
            }
        }
        let mut recorded: HashMap<TripKey, Vec<&Passage>> = HashMap::new();
        for passage in &passages {
            recorded
                .entry((passage.network, passage.trip_feed_id.as_str(), passage.operating_on))
                .or_default()
                .push(passage);
        }

        for (trip, observations) in trips {
            let recorded = recorded.get(&trip).map(Vec::as_slice).unwrap_or_default();
            let detected = recorded.iter().find(|passage| passage.origin == PassageOrigin::Gps);

            match verdict(
                &observations,
                latest.get(&trip.0).and_then(Option::as_ref),
                now.timestamp(),
            ) {
                Some(Verdict::Passed(passed_at)) => match detected {
                    Some(&passage) => {
                        let mut passage = passage.clone();
                        update!(passage {
                            status: PassageStatus::Passed,
                            passed_at: Some(passed_at),
                        })
                        .await?;
                    }
                    None => record_gps(stop, trip, &observations, PassageStatus::Passed, Some(passed_at)).await?,
                },
                Some(Verdict::NoData) if recorded.is_empty() => {
                    record_gps(stop, trip, &observations, PassageStatus::NoData, None).await?;
                }
                _ => {}
            }
        }

        Ok(())
    }
}

async fn record_gps(
    stop: &Stop,
    (network, trip_feed_id, operating_on): TripKey<'_>,
    observations: &[&Prediction],
    status: PassageStatus,
    passed_at: Option<Timestamp>,
) -> laravel::Result<()> {
    create!(Passage {
        stop: stop,
        network,
        trip_feed_id,
        route_short_name: observations[0].route_short_name.as_str(),
        operating_on,
        scheduled_at: scheduled_at(observations),
        status,
        passed_at,
        origin: PassageOrigin::Gps,
    })
    .await?;

    Ok(())
}

/// `observations` are one trip's predictions, oldest first.
fn verdict(observations: &[&Prediction], latest: Option<&SourceRequest>, now: Timestamp) -> Option<Verdict> {
    let live: Vec<&Prediction> = observations.iter().copied().filter(|p| p.live).collect();

    let Some(last_live) = live.last() else {
        let scheduled_at = scheduled_at(observations)?;
        return (scheduled_at.plus(NO_DATA_AFTER_MINUTES.minutes()) < now).then_some(Verdict::NoData);
    };

    // The last estimate taken while the bus was still on its way is the best arrival time we have.
    if let Some(index) = live.iter().position(|p| has_gone_past_the_stop(p)) {
        let estimate = live[index.saturating_sub(1)];
        return Some(Verdict::Passed(estimate.expected_at));
    }

    let left_the_response = latest.is_some_and(|request| {
        request.started_at > last_live.expected_at && observations.iter().all(|p| p.source_request_id != request.id)
    });
    left_the_response.then_some(Verdict::Passed(last_live.expected_at))
}

fn has_gone_past_the_stop(prediction: &Prediction) -> bool {
    matches!(
        (prediction.vehicle_stop_sequence, prediction.stop_sequence),
        (Some(vehicle), Some(stop)) if vehicle > stop
    )
}

fn scheduled_at(observations: &[&Prediction]) -> Option<Timestamp> {
    observations.iter().rev().find_map(|p| p.scheduled_at)
}

#[factory(Passage)]
pub struct PassageFactory;

impl PassageFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Passage> {
        let now = laravel::now();
        create!(Passage {
            stop: Stop::factory(),
            trip_feed_id: "3172899S700449P091700",
            route_short_name: "670",
            operating_on: now.date(),
            scheduled_at: Some(now.timestamp()),
            status: PassageStatus::Passed,
            passed_at: Some(now.timestamp()),
            origin: PassageOrigin::Gps,
        })
    }
}
