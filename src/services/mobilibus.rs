use laravel::cache;
use laravel::http::client::{self, Client};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Time;
use serde::{Deserialize, Serialize};
use std::time::Instant;

use crate::models::{FailureReason, Outcome, SourceRequest, Stop, Trigger};

pub const TIMEZONE: &str = "America/Sao_Paulo";
const ENDPOINT: &str = "https://mobilibus.com/api/departures";

/// A predicted arrival of one scheduled trip at a stop.
#[derive(Clone, Debug, Serialize, Deserialize)]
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

    /// Departures for the stop, reusing a successful query made in the last 30 seconds.
    /// When the source fails the failure is recorded and the list comes back empty.
    pub async fn departures(&self, stop: &Stop, trigger: Trigger) -> laravel::Result<Vec<Departure>> {
        let key = format!("departures:{}", stop.id);
        if let Some(departures) = cache::get::<Vec<Departure>>(&key).await? {
            return Ok(departures);
        }

        let started_at = laravel::now().timestamp();
        let clock = Instant::now();
        let result = match self.fetch(stop).await {
            Ok(board) => Ok(departures_from(board)?),
            Err(error) => Err(error),
        };
        let duration_ms = clock.elapsed().as_millis() as i64;

        let (outcome, failure_reason, http_status, trips_count) = match &result {
            Ok(departures) => (Outcome::Success, None, None, Some(departures.len() as i32)),
            Err(error) => {
                let (reason, status) = classify(error);
                tracing::warn!(stop_id = stop.id, %error, "mobilibus request failed");
                (Outcome::Failure, Some(reason), status, None)
            }
        };

        create!(SourceRequest {
            stop: stop,
            endpoint: ENDPOINT,
            started_at,
            duration_ms,
            outcome,
            failure_reason,
            http_status,
            trigger,
            trips_count,
        })
        .await?;

        match result {
            Ok(departures) => {
                cache::put(&key, &departures, 30.seconds()).await?;
                Ok(departures)
            }
            Err(_) => Ok(Vec::new()),
        }
    }

    async fn fetch(&self, stop: &Stop) -> Result<Board, client::Error> {
        self.http
            .get(ENDPOINT)
            .query([
                ("project_id", stop.project_id.to_string()),
                ("stop_id", stop.source_stop_id.to_string()),
            ])
            .ensure_successful()
            .await?
            .json()
    }
}

fn classify(error: &client::Error) -> (FailureReason, Option<i32>) {
    match error {
        client::Error::Connection(error) if error.is_timeout() => (FailureReason::Timeout, None),
        client::Error::Status(response) => (FailureReason::Http, Some(i32::from(response.status().as_u16()))),
        client::Error::Decode(_) => (FailureReason::UnexpectedFormat, None),
        _ => (FailureReason::Connection, None),
    }
}

fn departures_from(board: Board) -> laravel::Result<Vec<Departure>> {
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
