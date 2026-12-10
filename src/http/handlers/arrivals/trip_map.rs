use laravel::time::{Dates, Timestamp};
use serde::Serialize;

use crate::models::Network;
use crate::services::mobilibus::{Departure, DepartureStatus, Mobilibus, TripDetails};

/// A list item the map may show, with the stop it belongs to.
#[derive(Clone)]
pub struct ListedDeparture {
    pub source_stop_id: i64,
    pub departure: Departure,
}

/// The route, stop and bus of the selected trip, or why they are missing.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TripMap {
    network: Network,
    trip_feed_id: String,
    color: String,
    /// Tells a missing bus from a trip no bus has started.
    status: DepartureStatus,
    /// The source could not describe the trip; the other fields are empty.
    failed: bool,
    /// `[lat, lng]` points of the route.
    path: Vec<[f64; 2]>,
    stop: Option<Coordinates>,
    /// Absent unless the trip is live, or when the source does not list the vehicle.
    bus: Option<Bus>,
    /// The live buses due first, soonest first, plus the selected one when it is live and due later.
    buses: Vec<Bus>,
    /// Every stop of a page that lists several, marked whatever trip is selected.
    stops: Vec<StopMarker>,
}

#[derive(Serialize)]
pub struct StopMarker {
    pub lat: f64,
    pub lng: f64,
}

impl TripMap {
    pub fn with_stops(self, stops: Vec<StopMarker>) -> Self {
        Self { stops, ..self }
    }
}

#[derive(Serialize)]
struct Coordinates {
    lat: f64,
    lng: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Bus {
    network: Network,
    trip_feed_id: String,
    route_short_name: String,
    vehicle_id: String,
    lat: f64,
    lng: f64,
    heading: i32,
    position_at: Timestamp,
    age_seconds: i64,
    /// `[lat, lng]` points of the route still ahead of the bus, from its position to the stop.
    path: Vec<[f64; 2]>,
}

/// The requested item, else the first live one, else the first.
pub fn choose(listed: Vec<ListedDeparture>, requested: Option<(Network, &str)>) -> Option<ListedDeparture> {
    let position = requested
        .and_then(|(network, trip)| {
            listed
                .iter()
                .position(|item| item.departure.network == network && item.departure.trip_feed_id == trip)
        })
        .or_else(|| {
            listed
                .iter()
                .position(|item| item.departure.status() == DepartureStatus::Live)
        })
        .unwrap_or(0);

    listed.into_iter().nth(position)
}

pub async fn load(
    mobilibus: &Mobilibus,
    item: ListedDeparture,
    listed: &[ListedDeparture],
    now: Timestamp,
) -> laravel::Result<TripMap> {
    let buses = live_buses(
        mobilibus,
        listed,
        (item.departure.network, &item.departure.trip_feed_id),
        now,
    )
    .await?;
    let ListedDeparture {
        source_stop_id,
        departure,
    } = item;
    let details = mobilibus.trip_details(departure.network, departure.trip_id).await?;
    let status = departure.status();

    let Some(details) = details else {
        return Ok(TripMap {
            network: departure.network,
            trip_feed_id: departure.trip_feed_id,
            color: departure.color,
            status,
            failed: true,
            path: Vec::new(),
            stop: None,
            bus: None,
            buses,
            stops: Vec::new(),
        });
    };

    Ok(TripMap {
        network: departure.network,
        stop: stop_position(&details, source_stop_id),
        bus: bus_of(&details, &departure, now),
        buses,
        stops: Vec::new(),
        path: details.path,
        failed: false,
        trip_feed_id: departure.trip_feed_id,
        color: departure.color,
        status,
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

/// How many live buses the map shows, besides the selected one.
const MAP_BUSES: usize = 3;

/// The live buses due first, soonest first, and the selected one wherever it is due; a trip listed at two stops
/// counts once, and one the source cannot place gives way to the next.
async fn live_buses(
    mobilibus: &Mobilibus,
    listed: &[ListedDeparture],
    selected: (Network, &str),
    now: Timestamp,
) -> laravel::Result<Vec<Bus>> {
    let mut live: Vec<&ListedDeparture> = listed
        .iter()
        .filter(|item| item.departure.status() == DepartureStatus::Live)
        .collect();
    live.sort_by_key(|item| item.departure.expected_at);
    let mut buses: Vec<Bus> = Vec::new();

    for item in live {
        let departure = &item.departure;
        let is_selected = (departure.network, departure.trip_feed_id.as_str()) == selected;
        if (buses.len() >= MAP_BUSES && !is_selected)
            || buses
                .iter()
                .any(|bus| bus.network == departure.network && bus.trip_feed_id == departure.trip_feed_id)
        {
            continue;
        }
        let Some(details) = mobilibus.trip_details(departure.network, departure.trip_id).await? else {
            continue;
        };
        buses.extend(bus_of(&details, departure, now).map(|mut bus| {
            bus.path = path_ahead(
                &details.path,
                [bus.lat, bus.lng],
                stop_position(&details, item.source_stop_id),
            );
            bus
        }));
    }

    Ok(buses)
}

fn bus_of(details: &TripDetails, departure: &Departure, now: Timestamp) -> Option<Bus> {
    if departure.status() != DepartureStatus::Live {
        return None;
    }
    let vehicle_id = departure.vehicle_id.as_deref()?;
    let vehicle = details
        .vehicles
        .iter()
        .find(|vehicle| vehicle.vehicle_id == vehicle_id)?;

    Some(Bus {
        network: departure.network,
        trip_feed_id: departure.trip_feed_id.clone(),
        route_short_name: departure.route_short_name.clone(),
        vehicle_id: vehicle.vehicle_id.clone(),
        lat: vehicle.lat,
        lng: vehicle.lng,
        heading: vehicle.heading,
        position_at: vehicle.position_at,
        age_seconds: vehicle.position_at.diff_in_seconds(&now).max(0),
        path: Vec::new(),
    })
}

/// The route from the point nearest the bus to the point nearest the stop after it, or to its end without a stop.
fn path_ahead(path: &[[f64; 2]], bus: [f64; 2], stop: Option<Coordinates>) -> Vec<[f64; 2]> {
    let Some(from) = nearest(path, bus) else {
        return Vec::new();
    };
    let ahead = &path[from..];
    let to = stop
        .and_then(|stop| nearest(ahead, [stop.lat, stop.lng]))
        .unwrap_or(ahead.len() - 1);

    std::iter::once(bus).chain(ahead[..=to].iter().copied()).collect()
}

fn nearest(path: &[[f64; 2]], point: [f64; 2]) -> Option<usize> {
    let distance = |[lat, lng]: [f64; 2]| (lat - point[0]).powi(2) + (lng - point[1]).powi(2);

    (0..path.len()).min_by(|&a, &b| distance(path[a]).total_cmp(&distance(path[b])))
}
