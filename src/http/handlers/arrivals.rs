use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp};
use serde::Serialize;

use crate::models::{HiddenRoute, Outcome, SourceRequest, Stop, Trigger};
use crate::services::mobilibus::{Departure, Mobilibus, TIMEZONE};

const MINIMUM_ARRIVALS: usize = 3;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StopArrivals {
    id: i64,
    code: String,
    name: String,
    destination: String,
    arrivals: Vec<Arrival>,
    hidden_routes: Vec<HiddenLine>,
    source_failure: Option<SourceFailure>,
    /// When the source last answered for this stop, so the page can show how old the list is.
    updated_at: Option<Timestamp>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HiddenLine {
    id: i64,
    route_short_name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SourceFailure {
    /// Local time (HH:MM) of the last successful query, if there ever was one.
    last_success_at: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Arrival {
    trip_feed_id: String,
    route_short_name: String,
    route_long_name: String,
    expected_at: Timestamp,
    minutes: i64,
    live: bool,
}

pub async fn index(mobilibus: Inject<Mobilibus>) -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let mut stops = Vec::new();

    for stop in Stop::query().order_by(Stop::id.asc()).get().await? {
        let departures = mobilibus.departures(&stop, Trigger::Adhoc).await?;
        let last_success = SourceRequest::latest_success_for(&stop).await?;
        let source_failure = source_failure(&stop, last_success.as_ref()).await?;
        let hidden = HiddenRoute::query()
            .filter(HiddenRoute::stop_id.eq(stop.id))
            .order_by(HiddenRoute::route_short_name.asc())
            .get()
            .await?;
        stops.push(StopArrivals {
            arrivals: upcoming(&stop, departures, &hidden, now),
            hidden_routes: hidden
                .into_iter()
                .map(|route| HiddenLine {
                    id: route.id,
                    route_short_name: route.route_short_name,
                })
                .collect(),
            source_failure,
            updated_at: last_success.map(|request| request.started_at),
            id: stop.id,
            code: stop.code,
            name: stop.name,
            destination: stop.destination,
        });
    }

    Ok(inertia::render("Arrivals/Index", props! { stops }))
}

async fn source_failure(stop: &Stop, last_success: Option<&SourceRequest>) -> laravel::Result<Option<SourceFailure>> {
    let failed = SourceRequest::latest_for(stop)
        .await?
        .is_some_and(|request| request.outcome == Outcome::Failure);
    if !failed {
        return Ok(None);
    }

    let last_success_at = match last_success {
        Some(request) => Some(request.started_at.in_tz(TIMEZONE)?.format("%H:%M").to_string()),
        None => None,
    };

    Ok(Some(SourceFailure { last_success_at }))
}

/// The next hour of arrivals heading to the stop's destination, but never fewer than three.
fn upcoming(stop: &Stop, departures: Vec<Departure>, hidden: &[HiddenRoute], now: Timestamp) -> Vec<Arrival> {
    let mut departures: Vec<Departure> = departures
        .into_iter()
        .filter(|departure| {
            stop.heads_to(&departure.headsign)
                && departure.expected_at >= now
                && !hidden
                    .iter()
                    .any(|route| route.route_short_name == departure.route_short_name)
        })
        .collect();
    departures.sort_by_key(|departure| departure.expected_at);

    let horizon = now.plus(1.hour());
    let within_hour = departures
        .iter()
        .take_while(|departure| departure.expected_at <= horizon)
        .count();

    departures
        .into_iter()
        .take(within_hour.max(MINIMUM_ARRIVALS))
        .map(|departure| Arrival {
            minutes: now.diff_in_minutes(&departure.expected_at),
            trip_feed_id: departure.trip_feed_id,
            route_short_name: departure.route_short_name,
            route_long_name: departure.route_long_name,
            expected_at: departure.expected_at,
            live: departure.live,
        })
        .collect()
}
