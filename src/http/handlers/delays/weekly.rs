use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::Serialize;

use super::stats::median;
use super::trips::{Outcome, Trip, outcomes_by};
use crate::models::Network;

/// The median delay of one route in one Monday-to-Sunday week. Weeks with no delayed trip have no entry.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeekRoute {
    week_start: Date,
    route: String,
    network: Network,
    median_minutes: f64,
    trips: usize,
}

pub fn by_week(trips: &[Trip]) -> Vec<WeekRoute> {
    outcomes_by(trips, |trip| {
        Some((monday_of(trip.operating_on), trip.route.as_str(), trip.network))
    })
    .into_iter()
    .filter_map(|((week_start, route, network), outcomes)| {
        let delays: Vec<f64> = outcomes
            .into_iter()
            .filter_map(|outcome| match outcome {
                Outcome::Delay(minutes) => Some(*minutes),
                _ => None,
            })
            .collect();
        Some(WeekRoute {
            week_start,
            route: route.to_owned(),
            network,
            median_minutes: median(&delays)?,
            trips: delays.len(),
        })
    })
    .collect()
}

fn monday_of(day: Date) -> Date {
    let since_monday = i32::from(day.weekday().to_monday_zero_offset());
    day.checked_sub(since_monday.days())
        .expect("a week start is a valid date")
}
