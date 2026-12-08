use laravel::cache;
use laravel::http::client::{self, Client};
use laravel::model::{create, row};
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};
use laravel::time::{Timestamp, ZonedDateTime};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::time::Instant;

use crate::models::{FailureReason, Network, Outcome, Prediction, SourceRequest, Stop, Trigger};

pub const TIMEZONE: &str = "America/Sao_Paulo";
const ENDPOINT: &str = "https://mobilibus.com/api/departures";
const STOPS_ENDPOINT: &str = "https://mobilibus.com/api/stops";
const TRIP_DETAILS_ENDPOINT: &str = "https://mobilibus.com/api/trip-details";

/// Map tiles (zoom 14 indices) around the city centre, scanned to find a stop by its code.
const TILE_COLUMNS: std::ops::RangeInclusive<u32> = 5978..=5981;
const TILE_ROWS: std::ops::RangeInclusive<u32> = 9497..=9500;
/// Tiles around Florianópolis anyone may ask for, so the map can't be used to crawl the whole source.
const CITY_COLUMNS: std::ops::RangeInclusive<u32> = 5975..=5995;
const CITY_ROWS: std::ops::RangeInclusive<u32> = 9485..=9515;

/// A zoom 14 map tile as `(column, row)`.
pub type Tile = (u32, u32);

pub fn in_city((column, row): Tile) -> bool {
    CITY_COLUMNS.contains(&column) && CITY_ROWS.contains(&row)
}
/// The API wants the map zoom, while the tile indices are computed two zoom levels lower.
const MAP_ZOOM: u32 = 16;
const TILE_ZOOM: u32 = 14;

const REUSE_SECONDS: i64 = 30;
/// When the passenger asks for fresh data. The source's CDN keeps its answers for about this long.
const FRESH_REUSE_SECONDS: i64 = 15;

/// A stop found on the map by its public code.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundStop {
    pub stop_id: i64,
    pub code: Option<String>,
    pub name: String,
    pub address: String,
    pub lat: f64,
    pub lng: f64,
}

/// A stop standing close to a point, with the distance in metres.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NearbyStop {
    #[serde(flatten)]
    pub stop: FoundStop,
    pub distance: u32,
}

/// The zoom 14 tiles covering the square of `metres` around a point; a point near a tile edge reaches into its neighbour.
fn tiles_around((lat, lng): (f64, f64), metres: f64) -> Vec<Tile> {
    let dlat = (metres / EARTH_RADIUS_METRES).to_degrees();
    let dlng = dlat / lat.to_radians().cos();
    let (west, south) = tile_of(lat - dlat, lng - dlng);
    let (east, north) = tile_of(lat + dlat, lng + dlng);
    // Tile rows grow southwards.
    let (columns, rows) = (west..=east, north..=south);

    columns
        .flat_map(|column| rows.clone().map(move |row| (column, row)))
        .collect()
}

fn tile_of(lat: f64, lng: f64) -> Tile {
    let tiles = f64::from(1u32 << TILE_ZOOM);
    let column = (lng + 180.0) / 360.0 * tiles;
    let rad = lat.to_radians();
    let row = (1.0 - (rad.tan() + 1.0 / rad.cos()).ln() / std::f64::consts::PI) / 2.0 * tiles;

    (column as u32, row as u32)
}

const EARTH_RADIUS_METRES: f64 = 6_371_000.0;

/// Haversine distance.
fn distance_metres((lat1, lng1): (f64, f64), (lat2, lng2): (f64, f64)) -> f64 {
    let (dlat, dlng) = ((lat2 - lat1).to_radians(), (lng2 - lng1).to_radians());
    let a = (dlat / 2.0).sin().powi(2) + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlng / 2.0).sin().powi(2);

    2.0 * EARTH_RADIUS_METRES * a.sqrt().asin()
}

/// A predicted arrival of one scheduled trip at a stop.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Departure {
    pub network: Network,
    pub trip_id: i64,
    pub trip_feed_id: String,
    pub color: String,
    pub route_short_name: String,
    pub route_long_name: String,
    pub headsign: String,
    pub expected_at: Timestamp,
    pub vehicle_id: Option<String>,
    pub gps_at: Option<Timestamp>,
    /// Position of this stop along the trip.
    pub stop_sequence: i32,
    /// Position the live vehicle has reached along the trip; `-1` before it starts.
    pub vehicle_stop_sequence: Option<i32>,
    /// The service day the trip started on, which a trip crossing midnight keeps.
    pub operating_on: Date,
}

/// The `stopSequence` of a vehicle that was assigned to a trip but has not started it.
const NOT_STARTED: i32 = -1;

/// How much the source knows about a departure's bus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DepartureStatus {
    Live,
    /// A vehicle was assigned but has not started the trip, so it has no position yet.
    Assigned,
    Scheduled,
}

impl Departure {
    pub fn status(&self) -> DepartureStatus {
        match (&self.vehicle_id, self.vehicle_stop_sequence) {
            (None, _) => DepartureStatus::Scheduled,
            (Some(_), Some(NOT_STARTED)) => DepartureStatus::Assigned,
            (Some(_), _) => DepartureStatus::Live,
        }
    }
}

/// The route, stops and buses of one trip, as the source describes them.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TripDetails {
    /// The route as `[lat, lng]` points.
    pub path: Vec<[f64; 2]>,
    pub stops: Vec<TripStop>,
    pub vehicles: Vec<TripVehicle>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TripStop {
    pub stop_id: i64,
    pub lat: f64,
    pub lng: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TripVehicle {
    pub vehicle_id: String,
    pub lat: f64,
    pub lng: f64,
    pub heading: i32,
    #[serde(rename = "positionTime", with = "local_time")]
    pub position_at: Timestamp,
}

#[derive(Clone)]
pub struct Mobilibus {
    http: Client,
    /// How old an answer may be and still be reused.
    reuse_seconds: i64,
}

/// A successful query kept for 30 seconds so others can reuse it instead of calling the source.
#[derive(Serialize, Deserialize)]
struct RecentQuery {
    fetched_at: Timestamp,
    request_id: i64,
    trigger: Trigger,
    departures: Vec<Departure>,
}

/// What the source last said about a trip, which is nothing when it failed.
#[derive(Serialize, Deserialize)]
struct RecentTripDetails {
    fetched_at: Timestamp,
    details: Option<TripDetails>,
}

impl Mobilibus {
    pub fn new() -> Self {
        Self {
            http: Client::new()
                .timeout(10.seconds())
                .user_agent(concat!("BusTrack/", env!("CARGO_PKG_VERSION"))),
            reuse_seconds: REUSE_SECONDS,
        }
    }

    /// For a refresh the passenger asked for: only very recent answers are reused.
    pub fn fresh(&self) -> Self {
        Self {
            reuse_seconds: FRESH_REUSE_SECONDS,
            ..self.clone()
        }
    }

    fn reuses(&self, fetched_at: Timestamp) -> bool {
        fetched_at.diff_in_seconds(&laravel::now().timestamp()) < self.reuse_seconds
    }

    /// Departures of the stop in one network, reusing a recent successful query of that network.
    /// When the source fails the failure is recorded and the list comes back empty,
    /// as it does for a network the stop has no stop in.
    pub async fn departures(&self, stop: &Stop, network: Network, trigger: Trigger) -> laravel::Result<Vec<Departure>> {
        let Some(source_stop_id) = stop.source_stop_id_on(network) else {
            return Ok(Vec::new());
        };
        let key = format!("departures:{}:{}", stop.id, network.project_id());
        if let Some(recent) = cache::get::<RecentQuery>(&key).await?
            && self.reuses(recent.fetched_at)
        {
            // The automatic history must not depend on whether the page happened to be open.
            if trigger == Trigger::Automatic && recent.trigger != Trigger::Automatic {
                let observation = Observation {
                    stop_id: stop.id,
                    source_request_id: recent.request_id,
                    observed_at: laravel::now().timestamp(),
                    trigger,
                };
                record_predictions(&observation, &recent.departures).await?;
            }
            return Ok(recent.departures);
        }

        let (request, board) = self
            .call(
                Some(stop),
                network,
                trigger,
                ENDPOINT,
                board_query(network, source_stop_id),
            )
            .await?;
        let Some(board) = board else {
            return Ok(Vec::new());
        };
        let departures = departures_from(network, board)?;

        let observation = Observation {
            stop_id: stop.id,
            source_request_id: request.id,
            observed_at: request.started_at,
            trigger,
        };
        record_predictions(&observation, &departures).await?;
        let recent = RecentQuery {
            fetched_at: laravel::now().timestamp(),
            request_id: request.id,
            trigger,
            departures,
        };
        cache::put(&key, &recent, REUSE_SECONDS.seconds()).await?;

        Ok(recent.departures)
    }

    /// Details of a trip, reusing a recent answer, a failure included; `None` when the source failed.
    pub async fn trip_details(&self, network: Network, trip_id: i64) -> laravel::Result<Option<TripDetails>> {
        let project_id = network.project_id();
        let key = format!("trip-details:{project_id}:{trip_id}");
        if let Some(recent) = cache::get::<RecentTripDetails>(&key).await?
            && self.reuses(recent.fetched_at)
        {
            return Ok(recent.details);
        }

        let query = [("project_id", project_id.to_string()), ("trip_id", trip_id.to_string())];
        let (_, wire) = self
            .call::<WireTripDetails>(None, network, Trigger::Adhoc, TRIP_DETAILS_ENDPOINT, query)
            .await?;
        let recent = RecentTripDetails {
            fetched_at: laravel::now().timestamp(),
            details: wire.map(WireTripDetails::into_details),
        };
        cache::put(&key, &recent, REUSE_SECONDS.seconds()).await?;

        Ok(recent.details)
    }

    /// Departures of a stop that is not registered yet; `None` when the source failed.
    pub async fn preview_departures(
        &self,
        network: Network,
        source_stop_id: i64,
    ) -> laravel::Result<Option<Vec<Departure>>> {
        let (_, board) = self
            .call(
                None,
                network,
                Trigger::Adhoc,
                ENDPOINT,
                board_query(network, source_stop_id),
            )
            .await?;

        board.map(|board| departures_from(network, board)).transpose()
    }

    /// The stops on one zoom 14 map tile, kept for a day; `None` when the source failed.
    pub async fn tile_stops(&self, network: Network, column: u32, row: u32) -> laravel::Result<Option<Vec<FoundStop>>> {
        let project_id = network.project_id();
        let key = format!("stop-tile:{project_id}:{column}:{row}");
        if let Some(stops) = cache::get::<Vec<FoundStop>>(&key).await? {
            return Ok(Some(stops));
        }

        let query = [
            ("project_id", project_id.to_string()),
            ("tile", format!("{column},{row},{MAP_ZOOM}")),
        ];
        let (_, stops) = self
            .call::<Vec<FoundStop>>(None, network, Trigger::Adhoc, STOPS_ENDPOINT, query)
            .await?;
        let Some(stops) = stops else {
            return Ok(None);
        };

        let stops: Vec<FoundStop> = stops
            .into_iter()
            // Most metropolitan stops have no code; the SIM ones without it are not real stops.
            .filter(|stop| network == Network::Metropolitan || stop.code.is_some())
            .map(|stop| FoundStop {
                name: stop.name.trim().to_owned(),
                address: stop.address.trim().to_owned(),
                ..stop
            })
            .collect();
        // Stops seldom move.
        cache::put(&key, &stops, 1.day()).await?;

        Ok(Some(stops))
    }

    /// The stops of `network` within `metres` of a point, nearest first; `None` when the source failed.
    pub async fn stops_near(
        &self,
        network: Network,
        (lat, lng): (f64, f64),
        metres: f64,
    ) -> laravel::Result<Option<Vec<NearbyStop>>> {
        let mut nearby = Vec::new();
        for (column, row) in tiles_around((lat, lng), metres) {
            let Some(stops) = self.tile_stops(network, column, row).await? else {
                return Ok(None);
            };
            nearby.extend(stops.into_iter().filter_map(|stop| {
                let distance = distance_metres((lat, lng), (stop.lat, stop.lng));
                (distance <= metres).then_some(NearbyStop {
                    stop,
                    distance: distance.round() as u32,
                })
            }));
        }
        nearby.sort_by_key(|nearby| nearby.distance);

        Ok(Some(nearby))
    }

    /// The API has no lookup by code, so scan the map tiles until the stop shows up,
    /// starting with the tile the stop was picked on, when there is one.
    pub async fn find_stop(&self, network: Network, code: &str, hint: Option<Tile>) -> laravel::Result<Lookup> {
        let around_centre = TILE_COLUMNS.flat_map(|column| TILE_ROWS.map(move |row| (column, row)));
        let tiles = hint.filter(|&tile| in_city(tile)).into_iter().chain(around_centre);

        for (column, row) in tiles {
            let Some(stops) = self.tile_stops(network, column, row).await? else {
                return Ok(Lookup::Unavailable);
            };

            if let Some(stop) = stops.into_iter().find(|stop| stop.code.as_deref() == Some(code)) {
                return Ok(Lookup::Found(stop));
            }
        }

        Ok(Lookup::NotFound)
    }

    /// Calls the source and records the call in the request log. A failed call comes back as `None`.
    async fn call<T: Answer>(
        &self,
        stop: Option<&Stop>,
        network: Network,
        trigger: Trigger,
        endpoint: &str,
        query: [(&str, String); 2],
    ) -> laravel::Result<(SourceRequest, Option<T>)> {
        let started_at = laravel::now().timestamp();
        let clock = Instant::now();
        let result: Result<T, client::Error> = async {
            self.http
                .get(url_of(endpoint, &query))
                .ensure_successful()
                .await?
                .json()
        }
        .await;
        let duration_ms = clock.elapsed().as_millis() as i64;

        let (outcome, failure_reason, http_status, trips_count) = match &result {
            Ok(answer) => (Outcome::Success, None, None, answer.trips_count()),
            Err(error) => {
                let (reason, status) = classify(error);
                let stop_id = stop.map(|stop| stop.id);
                tracing::warn!(?stop_id, endpoint, %error, "mobilibus request failed");
                (Outcome::Failure, Some(reason), status, None)
            }
        };

        let request = create!(SourceRequest {
            stop_id: stop.map(|stop| stop.id),
            network,
            endpoint,
            started_at,
            duration_ms,
            outcome,
            failure_reason,
            http_status,
            trigger,
            trips_count,
        })
        .await?;

        Ok((request, result.ok()))
    }
}

/// What looking a stop up by its code came to.
pub enum Lookup {
    Found(FoundStop),
    NotFound,
    /// The source failed, so the stop may exist all the same.
    Unavailable,
}

/// A response body of the source, and how many trips it carries for the request log.
trait Answer: DeserializeOwned {
    fn trips_count(&self) -> Option<i32> {
        None
    }
}

impl Answer for Vec<FoundStop> {}

impl Answer for WireTripDetails {}

impl Answer for Board {
    fn trips_count(&self) -> Option<i32> {
        Some(self.trips.iter().map(|trip| trip.departures.len() as i32).sum())
    }
}

/// Built by hand because the source rejects a percent-encoded comma in `tile`; every value is digits and commas.
fn url_of(endpoint: &str, query: &[(&str, String)]) -> String {
    let pairs: Vec<String> = query.iter().map(|(name, value)| format!("{name}={value}")).collect();
    format!("{endpoint}?{}", pairs.join("&"))
}

fn board_query(network: Network, source_stop_id: i64) -> [(&'static str, String); 2] {
    [
        ("project_id", network.project_id().to_string()),
        ("stop_id", source_stop_id.to_string()),
    ]
}

/// Where a set of predictions came from.
struct Observation {
    stop_id: i64,
    source_request_id: i64,
    observed_at: Timestamp,
    trigger: Trigger,
}

async fn record_predictions(observation: &Observation, departures: &[Departure]) -> laravel::Result<()> {
    if departures.is_empty() {
        return Ok(());
    }

    let rows = departures.iter().map(|departure| {
        let live = departure.status() == DepartureStatus::Live;
        row!(Prediction {
            stop_id: observation.stop_id,
            source_request_id: observation.source_request_id,
            network: departure.network,
            trip_feed_id: departure.trip_feed_id.clone(),
            route_short_name: departure.route_short_name.clone(),
            scheduled_at: (!live).then_some(departure.expected_at),
            expected_at: departure.expected_at,
            live,
            vehicle_id: departure.vehicle_id.clone(),
            gps_at: departure.gps_at,
            stop_sequence: Some(departure.stop_sequence),
            vehicle_stop_sequence: departure.vehicle_stop_sequence,
            operating_on: Some(departure.operating_on),
            observed_at: observation.observed_at,
            trigger: observation.trigger,
        })
    });
    Prediction::insert(rows).await?;

    Ok(())
}

fn classify(error: &client::Error) -> (FailureReason, Option<i32>) {
    match error {
        client::Error::Connection(error) if error.is_timeout() => (FailureReason::Timeout, None),
        client::Error::Status(response) => (FailureReason::Http, Some(i32::from(response.status().as_u16()))),
        client::Error::Decode(_) => (FailureReason::UnexpectedFormat, None),
        _ => (FailureReason::Connection, None),
    }
}

fn departures_from(network: Network, board: Board) -> laravel::Result<Vec<Departure>> {
    // The API sends wall-clock times without a date, relative to the local service day.
    let now = laravel::now().in_tz(TIMEZONE)?;
    let today = now.date();
    let mut departures = Vec::new();

    for trip in board.trips {
        for departure in trip.departures {
            let date = if departure.next_day { today.tomorrow()? } else { today };
            let operating_on = operating_day(&departure.trip_feed_id, date, departure.time)?;

            departures.push(Departure {
                network,
                trip_id: trip.trip_id,
                color: trip.color.clone(),
                trip_feed_id: departure.trip_feed_id,
                route_short_name: trip.short_name.clone(),
                route_long_name: trip.long_name.clone(),
                headsign: trip.headsign.clone(),
                expected_at: date.to_datetime(departure.time).in_tz(TIMEZONE)?.timestamp(),
                vehicle_id: departure.vehicle_id,
                gps_at: match departure.gps_time {
                    Some(time) => Some(last_fix_at(&now, time)?),
                    None => None,
                },
                stop_sequence: trip.stop_sequence,
                vehicle_stop_sequence: departure.stop_sequence,
                operating_on,
            });
        }
    }

    Ok(departures)
}

/// The feed id ends with the trip's start time at its origin (`...P234500`), so a stop time
/// earlier in the day than that start means the trip began the day before.
fn operating_day(trip_feed_id: &str, date: Date, time: Time) -> laravel::Result<Date> {
    let started = trip_feed_id.rsplit_once('P').and_then(|(_, hhmmss)| {
        let part = |range: std::ops::Range<usize>| hhmmss.get(range)?.parse::<i8>().ok();
        Time::new(part(0..2)?, part(2..4)?, part(4..6)?, 0).ok()
    });

    Ok(match started {
        Some(started) if started > time => date.yesterday()?,
        _ => date,
    })
}

/// The GPS fix time has no date; a fix later than now was taken before midnight.
fn last_fix_at(now: &ZonedDateTime, time: Time) -> laravel::Result<Timestamp> {
    let today = now.date().to_datetime(time).in_tz(TIMEZONE)?;
    let fix = if today.timestamp() > now.timestamp() {
        now.date().yesterday()?.to_datetime(time).in_tz(TIMEZONE)?
    } else {
        today
    };
    Ok(fix.timestamp())
}

impl Default for Mobilibus {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Deserialize)]
struct Board {
    trips: Vec<Trip>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Trip {
    trip_id: i64,
    #[serde(default)]
    color: String,
    headsign: String,
    short_name: String,
    long_name: String,
    stop_sequence: i32,
    departures: Vec<RawDeparture>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDeparture {
    trip_feed_id: String,
    time: Time,
    next_day: bool,
    vehicle_id: Option<String>,
    gps_time: Option<Time>,
    stop_sequence: Option<i32>,
}

#[derive(Deserialize)]
struct WireTripDetails {
    shape: String,
    stops: Vec<TripStop>,
    vehicles: Vec<TripVehicle>,
}

impl WireTripDetails {
    fn into_details(self) -> TripDetails {
        TripDetails {
            path: decode_polyline(&self.shape),
            stops: self.stops,
            vehicles: self.vehicles,
        }
    }
}

/// The source marks the position time with a `Z` but it is São Paulo wall-clock time, not UTC.
mod local_time {
    use laravel::time::civil::DateTime;
    use laravel::time::{Dates, Timestamp};
    use serde::de::Error;
    use serde::{Deserialize, Deserializer, Serializer};

    use super::TIMEZONE;

    pub fn serialize<S: Serializer>(time: &Timestamp, serializer: S) -> Result<S::Ok, S::Error> {
        let local = time.in_tz(TIMEZONE).map_err(serde::ser::Error::custom)?;
        serializer.serialize_str(&local.format("%Y-%m-%dT%H:%M:%S"))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Timestamp, D::Error> {
        let text = String::deserialize(deserializer)?;
        let local: DateTime = text.trim_end_matches('Z').parse().map_err(D::Error::custom)?;
        Ok(local.in_tz(TIMEZONE).map_err(D::Error::custom)?.timestamp())
    }
}

/// Decodes a Google-format encoded polyline (precision 5) into `[lat, lng]` points.
fn decode_polyline(encoded: &str) -> Vec<[f64; 2]> {
    let mut bytes = encoded.bytes();
    let mut next_delta = move || -> Option<i64> {
        let (mut value, mut shift) = (0i64, 0);
        loop {
            let chunk = i64::from(bytes.next()?) - 63;
            value |= (chunk & 0x1f) << shift;
            shift += 5;
            if chunk < 0x20 {
                return Some(if value & 1 == 1 { !(value >> 1) } else { value >> 1 });
            }
        }
    };

    let (mut lat, mut lng) = (0i64, 0i64);
    let mut points = Vec::new();
    while let (Some(dlat), Some(dlng)) = (next_delta(), next_delta()) {
        lat += dlat;
        lng += dlng;
        points.push([lat as f64 / 1e5, lng as f64 / 1e5]);
    }
    points
}

#[cfg(test)]
mod geography_tests {
    use super::{distance_metres, tile_of, tiles_around};

    #[test]
    fn a_point_is_on_the_tile_the_source_listed_it_in() {
        assert_eq!(tile_of(-27.598409, -48.578141), (5981, 9499));
    }

    #[test]
    fn two_stops_across_the_sidewalk_are_a_few_metres_apart() {
        let distance = distance_metres((-27.598409, -48.578141), (-27.59844374, -48.57813388));
        assert!((3.0..5.0).contains(&distance), "{distance}");
    }

    #[test]
    fn a_point_in_the_middle_of_a_tile_needs_only_that_tile() {
        assert_eq!(tiles_around((-27.598409, -48.578141), 150.0), vec![(5981, 9499)]);
    }

    #[test]
    fn a_point_by_the_edge_reaches_into_the_neighbouring_tile() {
        // Tile column 5981 starts at this longitude.
        let west_edge = 5981.0 / 16384.0 * 360.0 - 180.0;
        let tiles = tiles_around((-27.598409, west_edge + 0.0005), 150.0);
        assert_eq!(tiles, vec![(5980, 9499), (5981, 9499)]);
    }
}
