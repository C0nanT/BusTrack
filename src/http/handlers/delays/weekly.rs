use std::collections::BTreeMap;

use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::Serialize;

use super::summary::median;
use super::trips::{Outcome, Trip};

/// The median delay of one route in one Monday-to-Sunday week. Weeks with no delayed trip have no entry.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeekRoute {
    week_start: Date,
    route: String,
    median_minutes: f64,
    trips: usize,
}

pub fn by_week(trips: &[Trip]) -> Vec<WeekRoute> {
    let mut delays: BTreeMap<(Date, &str), Vec<f64>> = BTreeMap::new();
    for trip in trips {
        if let Outcome::Delay(minutes) = trip.outcome {
            delays
                .entry((monday_of(trip.operating_on), trip.route.as_str()))
                .or_default()
                .push(minutes);
        }
    }

    delays
        .into_iter()
        .filter_map(|((week_start, route), mut minutes)| {
            minutes.sort_by(f64::total_cmp);
            Some(WeekRoute {
                week_start,
                route: route.to_owned(),
                median_minutes: median(&minutes)?,
                trips: minutes.len(),
            })
        })
        .collect()
}

fn monday_of(day: Date) -> Date {
    let since_monday = i32::from(day.weekday().to_monday_zero_offset());
    day.checked_sub(since_monday.days())
        .expect("a week start is a valid date")
}
