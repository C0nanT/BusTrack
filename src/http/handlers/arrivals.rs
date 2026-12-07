use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{HiddenRoute, Stop};
use crate::services::mobilibus::{Departure, Mobilibus};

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
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HiddenLine {
    id: i64,
    route_short_name: String,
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
        let departures = mobilibus.departures(&stop).await?;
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
            id: stop.id,
            code: stop.code,
            name: stop.name,
            destination: stop.destination,
        });
    }

    Ok(inertia::render("Arrivals/Index", props! { stops, fetchedAt => now }))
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
