use std::collections::HashMap;

use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;

use super::trips::Trip;
use crate::models::{PassageOrigin, Prediction};
use crate::services::mobilibus::TIMEZONE;

/// Lead time bands in minutes, each including its upper bound; a prediction made earlier than the last is left out.
const BANDS: [(f64, f64); 4] = [(0.0, 2.0), (2.0, 5.0), (5.0, 10.0), (10.0, 20.0)];

/// How far a live prediction can lead the passage: operating days run past midnight.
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
    manual_trips: usize,
    gps_only_trips: usize,
}

pub async fn of_live(stop_id: i64, from: Date, to: Date, trips: &[Trip]) -> laravel::Result<LiveReliability> {
    let passed: HashMap<(&str, Date), &Trip> = trips
        .iter()
        .filter(|trip| trip.passed_at.is_some())
        .map(|trip| ((trip.trip_feed_id.as_str(), trip.operating_on), trip))
        .collect();

    let since = from.in_tz(TIMEZONE)?.timestamp();
    let until = to.checked_add(SLACK_DAYS.days())?.in_tz(TIMEZONE)?.timestamp();
    let predictions = Prediction::query()
        .filter(Prediction::stop_id.eq(stop_id))
        .filter(Prediction::observed_at.ge(since))
        .filter(Prediction::observed_at.lt(until))
        .filter(Prediction::live.eq(true))
        .filter(Prediction::operating_on.is_not_null())
        .get()
        .await?;

    let mut errors: Vec<Vec<f64>> = vec![Vec::new(); BANDS.len()];
    for prediction in &predictions {
        let Some(operating_on) = prediction.operating_on else {
            continue;
        };
        let Some(passed_at) = passed
            .get(&(prediction.trip_feed_id.as_str(), operating_on))
            .and_then(|trip| trip.passed_at)
        else {
            continue;
        };
        let lead = minutes_between(prediction.observed_at, passed_at);
        if lead < 0.0 {
            continue;
        }
        let Some(band) = BANDS.iter().position(|&(_, high)| lead <= high) else {
            continue;
        };
        errors[band].push(minutes_between(passed_at, prediction.expected_at));
    }

    let bands = BANDS
        .iter()
        .zip(errors)
        .map(|(&(from_minutes, to_minutes), errors)| {
            let mean =
                |values: Vec<f64>| (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64);
            Band {
                from_minutes,
                to_minutes,
                count: errors.len(),
                mean_absolute_error_minutes: mean(errors.iter().map(|error| error.abs()).collect()),
                mean_error_minutes: mean(errors),
            }
        })
        .collect();

    Ok(LiveReliability {
        bands,
        manual_trips: passed
            .values()
            .filter(|trip| trip.origin == PassageOrigin::Manual)
            .count(),
        gps_only_trips: passed.values().filter(|trip| trip.origin == PassageOrigin::Gps).count(),
    })
}

/// Minutes from `earlier` to `later`.
fn minutes_between(earlier: Timestamp, later: Timestamp) -> f64 {
    (later.as_second() - earlier.as_second()) as f64 / 60.0
}
