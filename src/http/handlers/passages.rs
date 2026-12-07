use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};
use laravel::time::{Dates, Timestamp};
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Passage, PassageOrigin, PassageStatus, Prediction, Stop, Trigger, TripRef};
use crate::services::mobilibus::{Mobilibus, TIMEZONE};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ManualPassage {
    id: i64,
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
}

#[laravel::input]
#[validate(anyone)]
pub struct StorePassage {
    #[validate(required, label = "ponto")]
    stop_id: i64,
    #[validate(required, max_length(32), label = "linha")]
    route_short_name: String,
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
    let passages = Passage::query()
        .filter(Passage::origin.eq(PassageOrigin::Manual))
        .order_by(Passage::operating_on.desc())
        .order_by(Passage::id.desc())
        .get()
        .await?;

    let mut rows = Vec::new();
    for passage in passages {
        let stop = Stop::find_or_fail(passage.stop_id).await?;
        rows.push(ManualPassage {
            id: passage.id,
            stop_name: stop.name,
            route_short_name: passage.route_short_name,
            operating_on: passage.operating_on,
            scheduled_time: local_time(passage.scheduled_at)?,
            status: passage.status,
            passed_time: local_time(passage.passed_at)?,
        });
    }

    Ok(inertia::render("Passages/Index", props! { passages => rows }))
}

pub async fn create() -> laravel::Result<Page> {
    let stops: Vec<StopOption> = Stop::query()
        .order_by(Stop::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|stop| StopOption {
            id: stop.id,
            name: stop.name,
            code: stop.code,
        })
        .collect();
    let today = laravel::now().in_tz(TIMEZONE)?.date();

    Ok(inertia::render("Passages/Create", props! { stops, today }))
}

/// Ties the note to the line's trip scheduled closest to the given time.
pub async fn store(mobilibus: Inject<Mobilibus>, Valid(form): Valid<StorePassage>) -> laravel::Result<Redirect> {
    let Some(stop) = Stop::find(form.stop_id).await? else {
        invalid!(stop_id => "Ponto não encontrado.");
    };
    ensure_settled(form.status)?;

    let at = form.date.to_datetime(form.time).in_tz(TIMEZONE)?.timestamp();
    let Some(trip) = closest_trip(&mobilibus, &stop, &form.route_short_name, form.date, at).await? else {
        invalid!(route_short_name => "Essa linha não tem viagem nesse ponto.");
    };

    Passage::record_manual(&stop, trip, form.status, passed_at(form.status, at)).await?;

    Ok(redirect!(index))
}

pub async fn edit(passage: Passage) -> laravel::Result<Page> {
    let passage = manual(passage)?;
    let stop = Stop::find_or_fail(passage.stop_id).await?;
    let passed_at = passage.passed_at.map(|at| at.in_tz(TIMEZONE)).transpose()?;

    let form = PassageForm {
        id: passage.id,
        stop_name: stop.name,
        route_short_name: passage.route_short_name,
        status: passage.status,
        date: passed_at.as_ref().map_or(passage.operating_on, |at| at.date()),
        time: passed_at.map(|at| at.format("%H:%M").to_string()),
    };

    Ok(inertia::render("Passages/Edit", props! { passage => form }))
}

pub async fn update(passage: Passage, Valid(form): Valid<UpdatePassage>) -> laravel::Result<Redirect> {
    let mut passage = manual(passage)?;
    ensure_settled(form.status)?;
    let at = form.date.to_datetime(form.time).in_tz(TIMEZONE)?.timestamp();

    update!(passage {
        status: form.status,
        passed_at: passed_at(form.status, at),
    })
    .await?;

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

fn local_time(at: Option<Timestamp>) -> laravel::Result<Option<String>> {
    at.map(|at| Ok(at.in_tz(TIMEZONE)?.format("%H:%M").to_string()))
        .transpose()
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
    route_short_name: &str,
    date: Date,
    at: Timestamp,
) -> laravel::Result<Option<TripRef>> {
    let recorded = Prediction::query()
        .filter(Prediction::stop_id.eq(stop.id))
        .filter(Prediction::route_short_name.eq(route_short_name))
        .filter(Prediction::scheduled_at.is_not_null())
        .filter(Prediction::operating_on.is_not_null())
        .get()
        .await?;
    let candidates: Vec<Candidate> = recorded
        .into_iter()
        .filter_map(|prediction| {
            let scheduled_at = prediction.scheduled_at?;
            Some(Candidate {
                ranked_at: scheduled_at,
                trip: TripRef {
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
        .departures(stop, Trigger::Adhoc)
        .await?
        .into_iter()
        .filter(|departure| departure.route_short_name == route_short_name)
        .map(|departure| Candidate {
            ranked_at: departure.expected_at,
            trip: TripRef {
                trip_feed_id: departure.trip_feed_id,
                route_short_name: departure.route_short_name,
                operating_on: departure.operating_on,
                scheduled_at: (!departure.live).then_some(departure.expected_at),
            },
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

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::time::civil::date;

    fn candidate(trip: &str, day: Date, second: i64) -> Candidate {
        Candidate {
            trip: TripRef {
                trip_feed_id: trip.into(),
                route_short_name: "670".into(),
                operating_on: day,
                scheduled_at: None,
            },
            ranked_at: Timestamp::from_second(second).unwrap(),
        }
    }

    #[test]
    fn picks_the_trip_closest_to_the_noted_time_on_that_day() {
        let day = date(2026, 12, 8);
        let candidates = vec![
            candidate("early", day, 1_000),
            candidate("close", day, 5_200),
            candidate("late", day, 9_000),
            candidate("other day", date(2026, 12, 9), 5_000),
        ];

        let trip = nearest(candidates, Timestamp::from_second(5_000).unwrap(), day).unwrap();

        assert_eq!(trip.trip_feed_id, "close");
    }

    #[test]
    fn no_trip_on_the_day_means_no_match() {
        let candidates = vec![candidate("other day", date(2026, 12, 9), 5_000)];

        assert!(nearest(candidates, Timestamp::from_second(5_000).unwrap(), date(2026, 12, 8)).is_none());
    }
}
