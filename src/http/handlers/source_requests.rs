use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde::Serialize;

use crate::models::{FailureReason, Network, Outcome, SourceRequest, Stop, Trigger};
use crate::services::mobilibus::TIMEZONE;

const PER_PAGE: u64 = 25;

#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    day: Option<Date>,
    stop: Option<i64>,
    network: Option<Network>,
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
    network: Network,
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
        .filter(filters.network.map(|network| SourceRequest::network.eq(network)))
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
            network: request.network,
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

    Ok(inertia::render(
        "SourceRequests/Index",
        props! { requests, stops, filters },
    ))
}
