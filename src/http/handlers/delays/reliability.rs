use std::collections::{HashMap, HashSet};

use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::Serialize;

use super::stats::{mean, minutes_between};
use super::trips::{Trip, TripKey};
use crate::models::{Network, PassageOrigin, Prediction};
use crate::services::mobilibus::TIMEZONE;

/// Lead time bands in minutes, each including its upper bound; a prediction made earlier than the last is left out.
const BANDS: [(f64, f64); 4] = [(0.0, 2.0), (2.0, 5.0), (5.0, 10.0), (10.0, 20.0)];

/// How far a live prediction can trail the passage: operating days run past midnight.
const SLACK_DAYS: i32 = 2;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Band {
    from_minutes: f64,
    to_minutes: f64,
    count: usize,
    mean_error_minutes: Option<f64>,
    mean_absolute_error_minutes: Option<f64>,
}

/// How far the live predictions were from the real passage, over the trips that passed with a real time.
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveReliability {
    bands: Vec<Band>,
    /// Trips with at least one live prediction in a band, by the origin of their passage.
    manual_trips: usize,
    gps_only_trips: usize,
    /// Only metropolitan trips are in the analysis, and those never have a live prediction.
    no_live_data: bool,
}

pub async fn of_live(stop_id: i64, from: Date, to: Date, trips: &[Trip]) -> laravel::Result<LiveReliability> {
    let no_live_data = !trips.is_empty() && trips.iter().all(|trip| trip.network == Network::Metropolitan);
    let passed: HashMap<TripKey, &Trip> = trips
        .iter()
        .filter(|trip| trip.passed_at.is_some())
        .map(|trip| (trip.key(), trip))
        .collect();

    // A trip early in the operating day was predicted the evening before.
    let since = from.checked_sub(1.day())?.in_tz(TIMEZONE)?.timestamp();
    let until = to.checked_add(SLACK_DAYS.days())?.in_tz(TIMEZONE)?.timestamp();
    let predictions = Prediction::query()
        .filter(Prediction::stop_id.eq(stop_id))
        .filter(Prediction::network.eq(Network::Sim))
        .filter(Prediction::observed_at.ge(since))
        .filter(Prediction::observed_at.lt(until))
        .filter(Prediction::live.eq(true))
        .get()
        .await?;

    let mut signed_errors_by_band: Vec<Vec<f64>> = vec![Vec::new(); BANDS.len()];
    let mut contributing: HashSet<TripKey> = HashSet::new();
    for prediction in &predictions {
        let Some(operating_on) = prediction.operating_on else {
            continue;
        };
        let key = TripKey {
            network: prediction.network,
            trip_feed_id: &prediction.trip_feed_id,
            operating_on,
        };
        let Some(passed_at) = passed.get(&key).and_then(|trip| trip.passed_at) else {
            continue;
        };
        let lead = minutes_between(prediction.observed_at, passed_at);
        let Some(band) = BANDS.iter().position(|&(low, high)| lead >= low && lead <= high) else {
            continue;
        };
        signed_errors_by_band[band].push(minutes_between(passed_at, prediction.expected_at));
        contributing.insert(key);
    }

    let bands = BANDS
        .iter()
        .zip(signed_errors_by_band)
        .map(|(&(from_minutes, to_minutes), errors)| {
            let absolute_errors: Vec<f64> = errors.iter().map(|error| error.abs()).collect();
            Band {
                from_minutes,
                to_minutes,
                count: errors.len(),
                mean_error_minutes: mean(&errors),
                mean_absolute_error_minutes: mean(&absolute_errors),
            }
        })
        .collect();

    let trips_of = |origin: PassageOrigin| {
        contributing
            .iter()
            .filter(|key| passed.get(key).is_some_and(|trip| trip.origin == origin))
            .count()
    };

    Ok(LiveReliability {
        bands,
        manual_trips: trips_of(PassageOrigin::Manual),
        gps_only_trips: trips_of(PassageOrigin::Gps),
        no_live_data,
    })
}
