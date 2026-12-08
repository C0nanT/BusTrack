use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp};
use serde::Serialize;

use crate::models::{HiddenRoute, Network, Outcome, SourceRequest, Stop, Trigger};
use crate::services::mobilibus::{Departure, DepartureStatus, Mobilibus, TIMEZONE};

mod trip_map;

use trip_map::ListedDeparture;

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
    /// The networks whose latest query failed; the other networks still list their buses.
    source_failures: Vec<SourceFailure>,
    /// When the source last answered for this stop, so the page can show how old the list is.
    updated_at: Option<Timestamp>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HiddenLine {
    id: i64,
    network: Network,
    route_short_name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SourceFailure {
    network: Network,
    /// Local time (HH:MM) of the last successful query, if there ever was one.
    last_success_at: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Arrival {
    network: Network,
    trip_feed_id: String,
    route_short_name: String,
    route_long_name: String,
    expected_at: Timestamp,
    minutes: i64,
    status: DepartureStatus,
}

#[laravel::query]
pub struct MapQuery {
    /// The `trip_feed_id` of the list item the map shows.
    trip: Option<String>,
    /// The network of that trip, since feed ids of different networks may coincide.
    #[serde(default)]
    network: Network,
}

/// Sent by the page's refresh button. A header, so it does not stick to the URL the polling reloads.
const FRESH_HEADER: &str = "x-fresh";

pub async fn index(
    mobilibus: Inject<Mobilibus>,
    Query(query): Query<MapQuery>,
    request: Request,
) -> laravel::Result<Page> {
    let mobilibus = match request.header(FRESH_HEADER) {
        Some(_) => mobilibus.fresh(),
        None => (*mobilibus).clone(),
    };
    let now = laravel::now().timestamp();
    // Every visit, polling included, keeps the delays being recorded for a while.
    Stop::keep_collecting(now).await?;
    let mut stops = Vec::new();
    let mut listed_all = Vec::new();

    for stop in Stop::query().order_by(Stop::id.asc()).get().await? {
        let mut departures = Vec::new();
        let mut source_failures = Vec::new();
        let mut updated_at: Option<Timestamp> = None;
        for network in stop.networks() {
            departures.extend(mobilibus.departures(&stop, network, Trigger::Adhoc).await?);
            let last_success = SourceRequest::latest_success_for(&stop, network).await?;
            source_failures.extend(source_failure(&stop, network, last_success.as_ref()).await?);
            updated_at = updated_at.max(last_success.map(|request| request.started_at));
        }
        let hidden = HiddenRoute::query()
            .filter(HiddenRoute::stop_id.eq(stop.id))
            .order_by(HiddenRoute::route_short_name.asc())
            .get()
            .await?;
        let listed = upcoming(&stop, departures, &hidden, now);
        listed_all.extend(listed.iter().cloned().map(|departure| ListedDeparture {
            source_stop_id: stop.source_stop_id_on(departure.network).unwrap_or(stop.source_stop_id),
            departure,
        }));
        stops.push(StopArrivals {
            arrivals: listed
                .into_iter()
                .map(|departure| Arrival::from(departure, now))
                .collect(),
            hidden_routes: hidden
                .into_iter()
                .map(|route| HiddenLine {
                    id: route.id,
                    network: route.network,
                    route_short_name: route.route_short_name,
                })
                .collect(),
            source_failures,
            updated_at,
            id: stop.id,
            code: stop.code,
            name: stop.name,
            destination: stop.destination,
        });
    }

    let chosen = trip_map::choose(
        listed_all.clone(),
        query.trip.as_deref().map(|trip| (query.network, trip)),
    );

    Ok(inertia::render(
        "Arrivals/Index",
        props! {
            stops,
            map => inertia::lazy(async move || match chosen {
                Some(item) => Ok(Some(trip_map::load(&mobilibus, item, &listed_all, now).await?)),
                None => Ok::<_, laravel::Error>(None),
            }),
        },
    ))
}

async fn source_failure(
    stop: &Stop,
    network: Network,
    last_success: Option<&SourceRequest>,
) -> laravel::Result<Option<SourceFailure>> {
    let failed = SourceRequest::latest_for(stop, network)
        .await?
        .is_some_and(|request| request.outcome == Outcome::Failure);
    if !failed {
        return Ok(None);
    }

    let last_success_at = match last_success {
        Some(request) => Some(request.started_at.in_tz(TIMEZONE)?.format("%H:%M").to_string()),
        None => None,
    };

    Ok(Some(SourceFailure {
        network,
        last_success_at,
    }))
}

/// The next hour of arrivals of every network heading to the stop's destination, but never fewer than three.
fn upcoming(stop: &Stop, departures: Vec<Departure>, hidden: &[HiddenRoute], now: Timestamp) -> Vec<Departure> {
    let mut departures: Vec<Departure> = departures
        .into_iter()
        .filter(|departure| {
            stop.heads_to(departure.network, &departure.headsign)
                && departure.expected_at >= now
                && !hidden.iter().any(|route| {
                    route.network == departure.network && route.route_short_name == departure.route_short_name
                })
        })
        .collect();
    departures.sort_by_key(|departure| departure.expected_at);

    let horizon = now.plus(1.hour());
    let within_hour = departures
        .iter()
        .take_while(|departure| departure.expected_at <= horizon)
        .count();

    departures.truncate(within_hour.max(MINIMUM_ARRIVALS));
    departures
}

impl Arrival {
    fn from(departure: Departure, now: Timestamp) -> Self {
        Self {
            network: departure.network,
            minutes: now.diff_in_minutes(&departure.expected_at),
            status: departure.status(),
            trip_feed_id: departure.trip_feed_id,
            route_short_name: departure.route_short_name,
            route_long_name: departure.route_long_name,
            expected_at: departure.expected_at,
        }
    }
}
