use std::collections::{HashMap, HashSet};

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde::Serialize;

use crate::models::{FailureReason, Outcome, Prediction, SourceRequest, Stop, Trigger};
use crate::services::mobilibus::TIMEZONE;

const PER_PAGE: u64 = 25;
/// Days looked back for missed collections when no day is picked.
const MISSED_LOOKBACK_DAYS: i32 = 14;

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    day: Option<Date>,
    stop: Option<i64>,
    #[default]
    only_failures: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SourceRequestRow {
    id: i64,
    started_at: Timestamp,
    /// Empty for lookups made while registering a stop.
    stop_name: Option<String>,
    endpoint: String,
    outcome: Outcome,
    failure_reason: Option<FailureReason>,
    http_status: Option<i32>,
    duration_ms: i64,
    trigger: Trigger,
    trips_count: Option<i32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StopOption {
    id: i64,
    name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MissedCollection {
    date: Date,
    stop_id: i64,
    stop_name: String,
}

/// Window days that already ended without the task running: no automatic query and no automatic
/// predictions (the task records those when it reuses a query the page made moments before).
async fn missed_collections(filters: &Filters) -> laravel::Result<Vec<MissedCollection>> {
    let now = laravel::now();
    let today = now.in_tz(TIMEZONE)?.date();
    let days: Vec<Date> = match filters.day {
        Some(day) => vec![day],
        None => (0..MISSED_LOOKBACK_DAYS)
            .map(|ago| today.checked_sub(ago.days()))
            .collect::<Result<_, _>>()?,
    };
    let (Some(first), Some(last)) = (days.iter().min(), days.iter().max()) else {
        return Ok(Vec::new());
    };
    let from = first.in_tz(TIMEZONE)?.timestamp();
    let until = last.tomorrow()?.in_tz(TIMEZONE)?.timestamp();

    let stops = Stop::query()
        .filter(filters.stop.map(|stop| Stop::id.eq(stop)))
        .order_by(Stop::id.asc())
        .get()
        .await?;
    let requests = SourceRequest::query()
        .filter(SourceRequest::trigger.eq(Trigger::Automatic))
        .filter(SourceRequest::started_at.ge(from))
        .filter(SourceRequest::started_at.lt(until))
        .get()
        .await?;
    let predictions = Prediction::query()
        .filter(Prediction::trigger.eq(Trigger::Automatic))
        .filter(Prediction::observed_at.ge(from))
        .filter(Prediction::observed_at.lt(until))
        .get()
        .await?;

    let stops_by_id: HashMap<i64, &Stop> = stops.iter().map(|stop| (stop.id, stop)).collect();
    let collected: HashSet<(Date, i64)> = requests
        .iter()
        .filter_map(|request| Some((request.stop_id?, request.started_at)))
        .chain(
            predictions
                .iter()
                .map(|prediction| (prediction.stop_id, prediction.observed_at)),
        )
        .filter_map(|(stop_id, at)| {
            let local = at.in_tz(TIMEZONE).ok()?;
            stops_by_id
                .get(&stop_id)
                .is_some_and(|stop| stop.collects_at(&local))
                .then(|| (local.date(), stop_id))
        })
        .collect();

    let mut missed = Vec::new();
    for day in days {
        for stop in &stops {
            let weekday = day.weekday().to_monday_one_offset();
            let window_end = day.to_datetime(stop.collection_ends_at).in_tz(TIMEZONE)?.timestamp();
            if !stop.collection_weekdays.contains(&weekday)
                || window_end > now.timestamp()
                || window_end <= stop.created_at
                || collected.contains(&(day, stop.id))
            {
                continue;
            }
            missed.push(MissedCollection {
                date: day,
                stop_id: stop.id,
                stop_name: stop.name.clone(),
            });
        }
    }
    missed.sort_by(|a, b| b.date.cmp(&a.date).then(a.stop_id.cmp(&b.stop_id)));

    Ok(missed)
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let day = match filters.day {
        Some(day) => {
            let start = day.in_tz(TIMEZONE)?;
            Some((start.timestamp(), start.plus(1.day()).timestamp()))
        }
        None => None,
    };

    let requests = SourceRequest::query()
        .with(SourceRequest::stop)
        .filter(filters.stop.map(|stop| SourceRequest::stop_id.eq(stop)))
        .filter(day.map(|(start, _)| SourceRequest::started_at.ge(start)))
        .filter(day.map(|(_, end)| SourceRequest::started_at.lt(end)))
        .filter(
            filters
                .only_failures
                .then(|| SourceRequest::outcome.eq(Outcome::Failure)),
        )
        .order_by(SourceRequest::started_at.desc())
        .order_by(SourceRequest::id.desc())
        .paginate(PER_PAGE)
        .await?
        .appends(&filters)
        .map(|request| SourceRequestRow {
            id: request.id,
            started_at: request.started_at,
            stop_name: request.stop.as_ref().map(|stop| stop.name.clone()),
            endpoint: request.endpoint,
            outcome: request.outcome,
            failure_reason: request.failure_reason,
            http_status: request.http_status,
            duration_ms: request.duration_ms,
            trigger: request.trigger,
            trips_count: request.trips_count,
        });

    let stops: Vec<StopOption> = Stop::query()
        .order_by(Stop::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|stop| StopOption {
            id: stop.id,
            name: stop.name,
        })
        .collect();

    let missed_collections = missed_collections(&filters).await?;

    Ok(inertia::render(
        "SourceRequests/Index",
        props! { requests, stops, filters, missedCollections => missed_collections },
    ))
}
