use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp};
use serde::Serialize;

use crate::models::{Network, Outcome, SourceRequest, Stop, Trigger};
use crate::services::mobilibus::{Departure, DepartureStatus, Mobilibus, TIMEZONE};

pub(crate) mod hidden_lines;
pub(crate) mod trip_map;

use hidden_lines::{HiddenLine, HiddenLines};
use trip_map::ListedDeparture;

pub use hidden_lines::COOKIE as HIDDEN_LINES_COOKIE;

const MINIMUM_ARRIVALS: usize = 3;
/// Later buses would only lengthen a list nobody scrolls.
const MAXIMUM_ARRIVALS: usize = 5;

/// The stop the visitor last picked, kept in their browser like the hidden lines; the page shows only that stop.
pub const SELECTED_STOP_COOKIE: &str = "selected_stop";

/// A registered stop, as the page's stop picker lists it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StopChoice {
    id: i64,
    code: String,
    name: String,
    destination: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StopArrivals {
    pub(crate) id: i64,
    code: String,
    name: String,
    destinations: Vec<String>,
    /// `None` when the stop has no metropolitan stop linked, else whether its buses are hidden.
    metropolitan_hidden: Option<bool>,
    pub(crate) arrivals: Vec<Arrival>,
    hidden_routes: Vec<HiddenLine>,
    /// The networks whose latest query failed; the other networks still list their buses.
    pub(crate) source_failures: Vec<SourceFailure>,
    /// When the source last answered for this stop, so the page can show how old the list is.
    updated_at: Option<Timestamp>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SourceFailure {
    network: Network,
    /// Local time (HH:MM) of the last successful query, if there ever was one.
    last_success_at: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Arrival {
    network: Network,
    trip_feed_id: String,
    route_short_name: String,
    route_long_name: String,
    pub(crate) expected_at: Timestamp,
    minutes: i64,
    status: DepartureStatus,
}

#[laravel::query]
pub struct MapQuery {
    /// The `trip_feed_id` of the list item the map shows.
    pub(crate) trip: Option<String>,
    /// The network of that trip, since feed ids of different networks may coincide.
    #[serde(default)]
    pub(crate) network: Network,
}

/// Sent by the page's refresh button. A header, so it does not stick to the URL the polling reloads.
pub(crate) const FRESH_HEADER: &str = "x-fresh";

pub async fn index(
    mobilibus: Inject<Mobilibus>,
    Query(query): Query<MapQuery>,
    request: Request,
) -> laravel::Result<Page> {
    let mobilibus = match request.header(FRESH_HEADER) {
        Some(_) => mobilibus.fresh(),
        None => (*mobilibus).clone(),
    };
    let hidden = HiddenLines::from_cookie(request.cookie(hidden_lines::COOKIE));
    let now = laravel::now().timestamp();
    // Every visit, polling included, keeps the delays being recorded for a while.
    Stop::keep_collecting(now).await?;
    let registered = Stop::query().order_by(Stop::id.asc()).get().await?;
    let picked = picked_stop(&registered, request.cookie(SELECTED_STOP_COOKIE));
    let choices: Vec<StopChoice> = registered
        .iter()
        .map(|stop| StopChoice {
            id: stop.id,
            code: stop.code.clone(),
            name: stop.name.clone(),
            destination: stop.destination.clone(),
        })
        .collect();
    let mut stops = Vec::new();
    let mut listed_all = Vec::new();

    for stop in registered.into_iter().filter(|stop| Some(stop.id) == picked) {
        let (board, listed) = board(stop, &mobilibus, &hidden, now).await?;
        stops.push(board);
        listed_all.extend(listed);
    }

    let chosen = trip_map::choose(
        listed_all.clone(),
        query.trip.as_deref().map(|trip| (query.network, trip)),
    );

    Ok(inertia::render(
        "Arrivals/Index",
        props! {
            choices,
            stops,
            map => inertia::lazy(async move || match chosen {
                Some(item) => Ok(Some(trip_map::load(&mobilibus, item, &listed_all, now).await?)),
                None => Ok::<_, laravel::Error>(None),
            }),
        },
    ))
}

/// The stop named by the cookie, or the first registered one when the cookie is missing or names no stop.
fn picked_stop(registered: &[Stop], cookie: Option<String>) -> Option<i64> {
    let wanted = cookie.and_then(|value| value.parse::<i64>().ok());
    registered
        .iter()
        .find(|stop| Some(stop.id) == wanted)
        .or(registered.first())
        .map(|stop| stop.id)
}

/// One stop's upcoming buses as the page lists them, and the same departures for the trip map.
pub(crate) async fn board(
    stop: Stop,
    mobilibus: &Mobilibus,
    hidden: &HiddenLines,
    now: Timestamp,
) -> laravel::Result<(StopArrivals, Vec<ListedDeparture>)> {
    let mut departures = Vec::new();
    let mut source_failures = Vec::new();
    let mut updated_at: Option<Timestamp> = None;
    let shown = stop
        .networks()
        .into_iter()
        .filter(|&network| !hidden.hides_network(stop.id, network));
    for network in shown {
        departures.extend(mobilibus.departures(&stop, network, Trigger::Adhoc).await?);
        let last_success = SourceRequest::latest_success_for(&stop, network).await?;
        source_failures.extend(source_failure(&stop, network, last_success.as_ref()).await?);
        updated_at = updated_at.max(last_success.map(|request| request.started_at));
    }
    let listed = upcoming(&stop, departures, hidden, now);
    let for_map = listed
        .iter()
        .cloned()
        .map(|departure| ListedDeparture {
            source_stop_id: stop.source_stop_id_on(departure.network).unwrap_or(stop.source_stop_id),
            departure,
        })
        .collect();
    let board = StopArrivals {
        arrivals: listed
            .into_iter()
            .map(|departure| Arrival::from(departure, now))
            .collect(),
        hidden_routes: hidden.routes_of(stop.id),
        source_failures,
        updated_at,
        destinations: stop.destinations().cloned().collect(),
        metropolitan_hidden: stop
            .metropolitan_stop_id
            .map(|_| hidden.hides_network(stop.id, Network::Metropolitan)),
        id: stop.id,
        code: stop.code,
        name: stop.name,
    };

    Ok((board, for_map))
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

/// The next hour of arrivals of every network heading to the stop's destination, but never fewer than three nor
/// more than five.
fn upcoming(stop: &Stop, departures: Vec<Departure>, hidden: &HiddenLines, now: Timestamp) -> Vec<Departure> {
    let mut departures: Vec<Departure> = departures
        .into_iter()
        .filter(|departure| {
            stop.heads_to(departure.network, &departure.headsign)
                && departure.expected_at >= now
                && !hidden.hides(stop.id, departure.network, &departure.route_short_name)
        })
        .collect();
    departures.sort_by_key(|departure| departure.expected_at);

    let horizon = now.plus(1.hour());
    let within_hour = departures
        .iter()
        .take_while(|departure| departure.expected_at <= horizon)
        .count();

    departures.truncate(within_hour.clamp(MINIMUM_ARRIVALS, MAXIMUM_ARRIVALS));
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
