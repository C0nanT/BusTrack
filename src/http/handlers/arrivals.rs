use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp};
use serde::Serialize;

use crate::models::{HiddenRoute, Outcome, SourceRequest, Stop, Trigger};
use crate::services::mobilibus::{Departure, Mobilibus, TIMEZONE, TripDetails};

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

/// The route, stop and bus of the selected trip, or why they are missing.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TripMap {
    trip_feed_id: String,
    color: String,
    /// The source could not describe the trip; the other fields are empty.
    failed: bool,
    /// `[lat, lng]` points of the route.
    path: Vec<[f64; 2]>,
    stop: Option<Coordinates>,
    /// Absent for a scheduled trip, or when the source does not list the vehicle.
    bus: Option<Bus>,
}

#[derive(Serialize)]
struct Coordinates {
    lat: f64,
    lng: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Bus {
    vehicle_id: String,
    lat: f64,
    lng: f64,
    heading: i32,
    position_at: Timestamp,
    age_seconds: i64,
}

#[laravel::query]
pub struct MapQuery {
    /// The `trip_feed_id` of the list item the map shows.
    trip: Option<String>,
}

/// A list item the map may show, with the stop it belongs to.
struct Candidate {
    project_id: i32,
    source_stop_id: i64,
    departure: Departure,
}

pub async fn index(mobilibus: Inject<Mobilibus>, Query(query): Query<MapQuery>) -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let mut stops = Vec::new();
    let mut candidates = Vec::new();

    for stop in Stop::query().order_by(Stop::id.asc()).get().await? {
        let departures = mobilibus.departures(&stop, Trigger::Adhoc).await?;
        let last_success = SourceRequest::latest_success_for(&stop).await?;
        let source_failure = source_failure(&stop, last_success.as_ref()).await?;
        let hidden = HiddenRoute::query()
            .filter(HiddenRoute::stop_id.eq(stop.id))
            .order_by(HiddenRoute::route_short_name.asc())
            .get()
            .await?;
        let listed = upcoming(&stop, departures, &hidden, now);
        candidates.extend(listed.iter().cloned().map(|departure| Candidate {
            project_id: stop.project_id,
            source_stop_id: stop.source_stop_id,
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

    let selected = selected(candidates, query.trip.as_deref());
    let mobilibus = (*mobilibus).clone();

    Ok(inertia::render(
        "Arrivals/Index",
        props! {
            stops,
            map => inertia::lazy(async move || match selected {
                Some(candidate) => Ok(Some(trip_map(&mobilibus, candidate, now).await?)),
                None => Ok::<_, laravel::Error>(None),
            }),
        },
    ))
}

/// The requested item, else the first live one, else the first.
fn selected(candidates: Vec<Candidate>, trip: Option<&str>) -> Option<Candidate> {
    let position = trip
        .and_then(|trip| candidates.iter().position(|c| c.departure.trip_feed_id == trip))
        .or_else(|| candidates.iter().position(|c| c.departure.live))
        .unwrap_or(0);

    candidates.into_iter().nth(position)
}

async fn trip_map(mobilibus: &Mobilibus, candidate: Candidate, now: Timestamp) -> laravel::Result<TripMap> {
    let Candidate {
        project_id,
        source_stop_id,
        departure,
    } = candidate;
    let details = mobilibus.trip_details(project_id, departure.trip_id).await?;
    let Some(details) = details else {
        return Ok(TripMap {
            trip_feed_id: departure.trip_feed_id,
            color: departure.color,
            failed: true,
            path: Vec::new(),
            stop: None,
            bus: None,
        });
    };

    Ok(TripMap {
        stop: stop_position(&details, source_stop_id),
        bus: bus_of(&details, &departure, now),
        path: details.path,
        failed: false,
        trip_feed_id: departure.trip_feed_id,
        color: departure.color,
    })
}

fn stop_position(details: &TripDetails, source_stop_id: i64) -> Option<Coordinates> {
    details
        .stops
        .iter()
        .find(|stop| stop.stop_id == source_stop_id)
        .map(|stop| Coordinates {
            lat: stop.lat,
            lng: stop.lng,
        })
}

fn bus_of(details: &TripDetails, departure: &Departure, now: Timestamp) -> Option<Bus> {
    let vehicle_id = departure.vehicle_id.as_deref()?;
    let vehicle = details
        .vehicles
        .iter()
        .find(|vehicle| vehicle.vehicle_id == vehicle_id)?;

    Some(Bus {
        vehicle_id: vehicle.vehicle_id.clone(),
        lat: vehicle.lat,
        lng: vehicle.lng,
        heading: vehicle.heading,
        position_at: vehicle.position_at,
        age_seconds: now.diff_in_seconds(&vehicle.position_at).max(0),
    })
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
fn upcoming(stop: &Stop, departures: Vec<Departure>, hidden: &[HiddenRoute], now: Timestamp) -> Vec<Departure> {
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

    departures.truncate(within_hour.max(MINIMUM_ARRIVALS));
    departures
}

impl Arrival {
    fn from(departure: Departure, now: Timestamp) -> Self {
        Self {
            minutes: now.diff_in_minutes(&departure.expected_at),
            trip_feed_id: departure.trip_feed_id,
            route_short_name: departure.route_short_name,
            route_long_name: departure.route_long_name,
            expected_at: departure.expected_at,
            live: departure.live,
        }
    }
}
