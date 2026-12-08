use laravel::time::{Dates, Timestamp};
use serde::Serialize;

use crate::services::mobilibus::{Departure, DepartureStatus, Mobilibus, TripDetails};

/// A list item the map may show, with the stop it belongs to.
pub struct ListedDeparture {
    pub project_id: i32,
    pub source_stop_id: i64,
    pub departure: Departure,
}

/// The route, stop and bus of the selected trip, or why they are missing.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TripMap {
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

/// The requested item, else the first live one, else the first.
pub fn choose(listed: Vec<ListedDeparture>, requested: Option<&str>) -> Option<ListedDeparture> {
    let position = requested
        .and_then(|trip| listed.iter().position(|item| item.departure.trip_feed_id == trip))
        .or_else(|| {
            listed
                .iter()
                .position(|item| item.departure.status() == DepartureStatus::Live)
        })
        .unwrap_or(0);

    listed.into_iter().nth(position)
}

pub async fn load(mobilibus: &Mobilibus, item: ListedDeparture, now: Timestamp) -> laravel::Result<TripMap> {
    let ListedDeparture {
        project_id,
        source_stop_id,
        departure,
    } = item;
    let details = mobilibus.trip_details(project_id, departure.trip_id).await?;
    let status = departure.status();

    let Some(details) = details else {
        return Ok(TripMap {
            trip_feed_id: departure.trip_feed_id,
            color: departure.color,
            status,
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
        vehicle_id: vehicle.vehicle_id.clone(),
        lat: vehicle.lat,
        lng: vehicle.lng,
        heading: vehicle.heading,
        position_at: vehicle.position_at,
        age_seconds: vehicle.position_at.diff_in_seconds(&now).max(0),
    })
}
