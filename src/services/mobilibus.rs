use laravel::http::client::Client;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Time;
use serde::{Deserialize, Serialize};

use crate::models::Stop;

pub const TIMEZONE: &str = "America/Sao_Paulo";

/// Map tiles (zoom 14 indices) covering Florianópolis, scanned to find a stop by its code.
const TILE_COLUMNS: std::ops::RangeInclusive<u32> = 5978..=5981;
const TILE_ROWS: std::ops::RangeInclusive<u32> = 9497..=9500;
/// The API wants the map zoom, while the tile indices are computed two zoom levels lower.
const MAP_ZOOM: u32 = 16;

/// A stop found on the map by its public code.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundStop {
    #[serde(rename = "stopId")]
    pub source_stop_id: i64,
    pub code: String,
    pub name: String,
    pub address: String,
    pub lat: f64,
    pub lng: f64,
}

/// A predicted arrival of one scheduled trip at a stop.
#[derive(Clone, Debug)]
pub struct Departure {
    pub trip_feed_id: String,
    pub route_short_name: String,
    pub route_long_name: String,
    pub headsign: String,
    pub expected_at: Timestamp,
    pub live: bool,
}

pub struct Mobilibus {
    http: Client,
}

impl Mobilibus {
    pub fn new() -> Self {
        Self {
            http: Client::new()
                .timeout(10.seconds())
                .user_agent(concat!("BusTrack/", env!("CARGO_PKG_VERSION"))),
        }
    }

    pub async fn departures(&self, stop: &Stop) -> laravel::Result<Vec<Departure>> {
        self.departures_at(stop.project_id, stop.source_stop_id).await
    }

    pub async fn departures_at(&self, project_id: i32, source_stop_id: i64) -> laravel::Result<Vec<Departure>> {
        let board: Board = self
            .http
            .get("https://mobilibus.com/api/departures")
            .query([
                ("project_id", project_id.to_string()),
                ("stop_id", source_stop_id.to_string()),
            ])
            .ensure_successful()
            .await?
            .json()?;

        // The API sends wall-clock times without a date, relative to the local service day.
        let today = laravel::now().in_tz(TIMEZONE)?.date();
        let mut departures = Vec::new();

        for trip in board.trips {
            for departure in trip.departures {
                let date = if departure.next_day { today.tomorrow()? } else { today };

                departures.push(Departure {
                    trip_feed_id: departure.trip_feed_id,
                    route_short_name: trip.short_name.clone(),
                    route_long_name: trip.long_name.clone(),
                    headsign: trip.headsign.clone(),
                    expected_at: date.to_datetime(departure.time).in_tz(TIMEZONE)?.timestamp(),
                    live: departure.vehicle_id.is_some() || departure.gps_time.is_some(),
                });
            }
        }

        Ok(departures)
    }
}

impl Mobilibus {
    /// The API has no lookup by code, so scan the map tiles around the city until the stop shows up.
    pub async fn find_stop(&self, project_id: i32, code: &str) -> laravel::Result<Option<FoundStop>> {
        for column in TILE_COLUMNS {
            for row in TILE_ROWS {
                let stops: Vec<FoundStop> = self
                    .http
                    .get("https://mobilibus.com/api/stops")
                    .query([
                        ("project_id", project_id.to_string()),
                        ("tile", format!("{column},{row},{MAP_ZOOM}")),
                    ])
                    .ensure_successful()
                    .await?
                    .json()?;

                if let Some(stop) = stops.into_iter().find(|stop| stop.code == code) {
                    return Ok(Some(FoundStop {
                        name: stop.name.trim().to_owned(),
                        address: stop.address.trim().to_owned(),
                        ..stop
                    }));
                }
            }
        }

        Ok(None)
    }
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
    headsign: String,
    short_name: String,
    long_name: String,
    departures: Vec<RawDeparture>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDeparture {
    trip_feed_id: String,
    time: Time,
    next_day: bool,
    vehicle_id: Option<String>,
    gps_time: Option<String>,
}
