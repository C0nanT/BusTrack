use laravel::http::client::Client;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Time;
use serde::Deserialize;

use crate::models::Stop;

pub const TIMEZONE: &str = "America/Sao_Paulo";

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
        let board: Board = self
            .http
            .get("https://mobilibus.com/api/departures")
            .query([
                ("project_id", stop.project_id.to_string()),
                ("stop_id", stop.source_stop_id.to_string()),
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
