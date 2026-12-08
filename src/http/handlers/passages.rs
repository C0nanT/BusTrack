use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Network, Passage, PassageOrigin, PassageStatus, Prediction, Stop, Trigger, TripRef};
use crate::services::mobilibus::{DepartureStatus, Mobilibus, TIMEZONE};

const PER_PAGE: u64 = 25;
const ROUTE_SUGGESTION_DAYS: i64 = 7;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ManualPassage {
    id: i64,
    network: Network,
    stop_name: String,
    route_short_name: String,
    operating_on: Date,
    scheduled_time: Option<String>,
    status: PassageStatus,
    passed_time: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PassageForm {
    id: i64,
    network: Network,
    stop_name: String,
    route_short_name: String,
    status: PassageStatus,
    date: Date,
    time: Option<String>,
}

#[derive(Serialize)]
struct StopOption {
    id: i64,
    name: String,
    code: String,
    networks: Vec<Network>,
}

/// A line seen at a stop, offered as a suggestion when noting a passage.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RouteOption {
    stop_id: i64,
    network: Network,
    route_short_name: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct StorePassage {
    #[validate(required, label = "ponto")]
    stop_id: i64,
    #[validate(required, max_length(32), label = "linha")]
    route_short_name: String,
    #[serde(default)]
    network: Network,
    #[validate(required, label = "data")]
    date: Date,
    #[validate(required, label = "horário")]
    time: Time,
    #[validate(required, label = "situação")]
    status: PassageStatus,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdatePassage {
    #[validate(required, label = "data")]
    date: Date,
    #[validate(required, label = "horário")]
    time: Time,
    #[validate(required, label = "situação")]
    status: PassageStatus,
}

pub async fn index() -> laravel::Result<Page> {
    let zone = TimeZone::get(TIMEZONE)?;
    let passages = Passage::query()
        .with(Passage::stop)
        .filter(Passage::origin.eq(PassageOrigin::Manual))
        .order_by(Passage::operating_on.desc())
        .order_by(Passage::id.desc())
        .paginate(PER_PAGE)
        .await?
        .map(|passage| ManualPassage {
            id: passage.id,
            network: passage.network,
            stop_name: passage.stop.name.clone(),
            route_short_name: passage.route_short_name,
            operating_on: passage.operating_on,
            scheduled_time: local_time(passage.scheduled_at, &zone),
            status: passage.status,
            passed_time: local_time(passage.passed_at, &zone),
        });

    Ok(inertia::render("Passages/Index", props! { passages }))
}

pub async fn create() -> laravel::Result<Page> {
    let stops = Stop::query().order_by(Stop::id.asc()).get().await?;
    let today = laravel::now().in_tz(TIMEZONE)?.date();

    let mut routes = db::table("predictions")
        .select(["stop_id", "network", "route_short_name"])
        .filter(col("operating_on").ge(today - ROUTE_SUGGESTION_DAYS.days()))
        .distinct()
        .get::<(i64, Network, String)>()
        .await?;
    // Sorted here because the network is stored as text, which would put the metropolitan one first.
    routes.sort();
    let routes: Vec<RouteOption> = routes
        .into_iter()
        .map(|(stop_id, network, route_short_name)| RouteOption {
            stop_id,
            network,
            route_short_name,
        })
        .collect();
    let stops: Vec<StopOption> = stops
        .into_iter()
        .map(|stop| StopOption {
            networks: stop.networks(),
            id: stop.id,
            name: stop.name,
            code: stop.code,
        })
        .collect();

    Ok(inertia::render("Passages/Create", props! { stops, routes, today }))
}

/// Ties the note to the line's trip scheduled closest to the given time.
pub async fn store(mobilibus: Inject<Mobilibus>, Valid(form): Valid<StorePassage>) -> laravel::Result<Redirect> {
    let Some(stop) = Stop::find(form.stop_id).await? else {
        invalid!(stop_id => "Ponto não encontrado.");
    };
    ensure_settled(form.status)?;

    let at = local_instant(form.date, form.time)?;
    let Some(trip) = closest_trip(&mobilibus, &stop, form.network, &form.route_short_name, form.date, at).await? else {
        invalid!(route_short_name => "Essa linha não tem viagem nesse ponto.");
    };

    Passage::record_manual(&stop, trip, form.status, passed_at(form.status, at)).await?;

    Ok(redirect!(index))
}

pub async fn edit(passage: Passage) -> laravel::Result<Page> {
    let passage = manual(passage)?;
    let stop = Stop::find_or_fail(passage.stop_id).await?;
    // A "did not pass" note has no time of its own, so the form starts from the trip's timetable time.
    let noted_at = passage.passed_at.or(passage.scheduled_at);
    let zone = TimeZone::get(TIMEZONE)?;

    let form = PassageForm {
        id: passage.id,
        network: passage.network,
        stop_name: stop.name,
        route_short_name: passage.route_short_name,
        status: passage.status,
        date: noted_at.map_or(passage.operating_on, |at| at.to_zoned_datetime(zone.clone()).date()),
        time: local_time(noted_at, &zone),
    };

    Ok(inertia::render("Passages/Edit", props! { passage => form }))
}

/// A corrected date or time may point at another trip of the line, so the record is tied again like a new note.
pub async fn update(
    passage: Passage,
    mobilibus: Inject<Mobilibus>,
    Valid(form): Valid<UpdatePassage>,
) -> laravel::Result<Redirect> {
    let passage = manual(passage)?;
    ensure_settled(form.status)?;
    let stop = Stop::find_or_fail(passage.stop_id).await?;

    let at = local_instant(form.date, form.time)?;
    let Some(trip) = closest_trip(
        &mobilibus,
        &stop,
        passage.network,
        &passage.route_short_name,
        form.date,
        at,
    )
    .await?
    else {
        invalid!(date => "Essa linha não tem viagem nesse dia.");
    };

    let recorded = Passage::record_manual(&stop, trip, form.status, passed_at(form.status, at)).await?;
    if recorded.id != passage.id {
        passage.delete().await?;
    }

    Ok(redirect!(index))
}

pub async fn destroy(passage: Passage) -> laravel::Result<Redirect> {
    manual(passage)?.delete().await?;

    Ok(redirect!(index))
}

/// Only the user's own records can be changed; GPS ones are the detection's.
fn manual(passage: Passage) -> laravel::Result<Passage> {
    if passage.origin != PassageOrigin::Manual {
        return Err(laravel::abort(404));
    }

    Ok(passage)
}

/// A person can say a bus passed or did not; "no data" is the detection's word.
fn ensure_settled(status: PassageStatus) -> laravel::Result<()> {
    if status == PassageStatus::NoData {
        invalid!(status => "Escolha passou ou não passou.");
    }

    Ok(())
}

fn passed_at(status: PassageStatus, at: Timestamp) -> Option<Timestamp> {
    (status == PassageStatus::Passed).then_some(at)
}

fn local_instant(date: Date, time: Time) -> laravel::Result<Timestamp> {
    Ok(date.to_datetime(time).in_tz(TIMEZONE)?.timestamp())
}

fn local_time(at: Option<Timestamp>, zone: &TimeZone) -> Option<String> {
    at.map(|at| at.to_zoned_datetime(zone.clone()).strftime("%H:%M").to_string())
}

/// A trip of the line seen at the stop, with the time it is ranked by.
struct Candidate {
    trip: TripRef,
    ranked_at: Timestamp,
}

/// Looks among the recorded predictions first, then asks the source (only for today's timetable).
async fn closest_trip(
    mobilibus: &Mobilibus,
    stop: &Stop,
    network: Network,
    route_short_name: &str,
    date: Date,
    at: Timestamp,
) -> laravel::Result<Option<TripRef>> {
    let recorded = Prediction::query()
        .filter(Prediction::stop_id.eq(stop.id))
        .filter(Prediction::network.eq(network))
        .filter(Prediction::route_short_name.eq(route_short_name))
        .filter(Prediction::operating_on.eq(date))
        .filter(Prediction::scheduled_at.is_not_null())
        .get()
        .await?;
    let candidates: Vec<Candidate> = recorded
        .into_iter()
        .filter_map(|prediction| {
            let scheduled_at = prediction.scheduled_at?;
            Some(Candidate {
                ranked_at: scheduled_at,
                trip: TripRef {
                    network: prediction.network,
                    trip_feed_id: prediction.trip_feed_id,
                    route_short_name: prediction.route_short_name,
                    operating_on: prediction.operating_on?,
                    scheduled_at: Some(scheduled_at),
                },
            })
        })
        .collect();
    if let Some(trip) = nearest(candidates, at, date) {
        return Ok(Some(trip));
    }

    if date != laravel::now().in_tz(TIMEZONE)?.date() {
        return Ok(None);
    }

    let candidates = mobilibus
        .departures(stop, network, Trigger::Adhoc)
        .await?
        .into_iter()
        .filter(|departure| departure.route_short_name == route_short_name)
        .map(|departure| {
            let live = departure.status() == DepartureStatus::Live;
            Candidate {
                ranked_at: departure.expected_at,
                trip: TripRef {
                    network: departure.network,
                    trip_feed_id: departure.trip_feed_id,
                    route_short_name: departure.route_short_name,
                    operating_on: departure.operating_on,
                    scheduled_at: (!live).then_some(departure.expected_at),
                },
            }
        })
        .collect();

    Ok(nearest(candidates, at, date))
}

/// Among the trips of the given service day, the one ranked closest to `at`.
fn nearest(candidates: Vec<Candidate>, at: Timestamp, date: Date) -> Option<TripRef> {
    candidates
        .into_iter()
        .filter(|candidate| candidate.trip.operating_on == date)
        .min_by_key(|candidate| candidate.ranked_at.as_second().abs_diff(at.as_second()))
        .map(|candidate| candidate.trip)
}
