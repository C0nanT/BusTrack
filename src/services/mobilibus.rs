use laravel::cache;
use laravel::http::client::{self, Client};
use laravel::model::{create, row};
use laravel::prelude::*;
use laravel::time::civil::{Date, Time};
use laravel::time::{Timestamp, ZonedDateTime};
use serde::{Deserialize, Serialize};
use std::time::Instant;

use crate::models::{FailureReason, Outcome, Prediction, SourceRequest, Stop, Trigger};

pub const TIMEZONE: &str = "America/Sao_Paulo";
const ENDPOINT: &str = "https://mobilibus.com/api/departures";
const STOPS_ENDPOINT: &str = "https://mobilibus.com/api/stops";

/// Map tiles (zoom 14 indices) covering Florianópolis, scanned to find a stop by its code.
const TILE_COLUMNS: std::ops::RangeInclusive<u32> = 5978..=5981;
const TILE_ROWS: std::ops::RangeInclusive<u32> = 9497..=9500;
/// The API wants the map zoom, while the tile indices are computed two zoom levels lower.
const MAP_ZOOM: u32 = 16;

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

/// A predicted arrival of one scheduled trip at a stop.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Departure {
    pub trip_feed_id: String,
    pub route_short_name: String,
    pub route_long_name: String,
    pub headsign: String,
    pub expected_at: Timestamp,
    pub live: bool,
    pub vehicle_id: Option<String>,
    pub gps_at: Option<Timestamp>,
    /// Position of this stop along the trip.
    pub stop_sequence: i32,
    /// Position the live vehicle has reached along the trip; `-1` before it starts.
    pub vehicle_stop_sequence: Option<i32>,
    /// The service day the trip started on, which a trip crossing midnight keeps.
    pub operating_on: Date,
}

pub struct Mobilibus {
    http: Client,
}

/// A successful query kept for 30 seconds so others can reuse it instead of calling the source.
#[derive(Serialize, Deserialize)]
struct RecentQuery {
    request_id: i64,
    trigger: Trigger,
    departures: Vec<Departure>,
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
        if let Some(recent) = cache::get::<RecentQuery>(&key).await? {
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

        let request = create!(SourceRequest {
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
                let observation = Observation {
                    stop_id: request.stop_id,
                    source_request_id: request.id,
                    observed_at: request.started_at,
                    trigger,
                };
                record_predictions(&observation, &departures).await?;
                let recent = RecentQuery {
                    request_id: request.id,
                    trigger,
                    departures,
                };
                cache::put(&key, &recent, 30.seconds()).await?;
                Ok(recent.departures)
            }
            Err(_) => Ok(Vec::new()),
        }
    }

    async fn fetch(&self, stop: &Stop) -> Result<Board, client::Error> {
        self.fetch_board(stop.project_id, stop.source_stop_id).await
    }

    async fn fetch_board(&self, project_id: i32, source_stop_id: i64) -> Result<Board, client::Error> {
        self.http
            .get(ENDPOINT)
            .query([
                ("project_id", project_id.to_string()),
                ("stop_id", source_stop_id.to_string()),
            ])
            .ensure_successful()
            .await?
            .json()
    }

    /// Departures of a stop that is not registered yet, so there is no stop to log the query against.
    pub async fn preview_departures(&self, project_id: i32, source_stop_id: i64) -> laravel::Result<Vec<Departure>> {
        departures_from(self.fetch_board(project_id, source_stop_id).await?)
    }

    /// The API has no lookup by code, so scan the map tiles around the city until the stop shows up.
    pub async fn find_stop(&self, project_id: i32, code: &str) -> laravel::Result<Option<FoundStop>> {
        for column in TILE_COLUMNS {
            for row in TILE_ROWS {
                let stops: Vec<FoundStop> = self
                    .http
                    .get(STOPS_ENDPOINT)
                    .query([
                        ("project_id", project_id.to_string()),
                        ("tile", format!("{column},{row},{MAP_ZOOM}")),
                    ])
                    .ensure_successful()
                    .await?
                    .json()?;

                if let Some(stop) = stops.into_iter().find(|stop| stop.code.as_deref() == Some(code)) {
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
        row!(Prediction {
            stop_id: observation.stop_id,
            source_request_id: observation.source_request_id,
            trip_feed_id: departure.trip_feed_id.clone(),
            route_short_name: departure.route_short_name.clone(),
            scheduled_at: (!departure.live).then_some(departure.expected_at),
            expected_at: departure.expected_at,
            live: departure.live,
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

fn departures_from(board: Board) -> laravel::Result<Vec<Departure>> {
    // The API sends wall-clock times without a date, relative to the local service day.
    let now = laravel::now().in_tz(TIMEZONE)?;
    let today = now.date();
    let mut departures = Vec::new();

    for trip in board.trips {
        for departure in trip.departures {
            let date = if departure.next_day { today.tomorrow()? } else { today };
            let operating_on = operating_day(&departure.trip_feed_id, date, departure.time)?;

            departures.push(Departure {
                trip_feed_id: departure.trip_feed_id,
                route_short_name: trip.short_name.clone(),
                route_long_name: trip.long_name.clone(),
                headsign: trip.headsign.clone(),
                expected_at: date.to_datetime(departure.time).in_tz(TIMEZONE)?.timestamp(),
                live: departure.vehicle_id.is_some() || departure.gps_time.is_some(),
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
