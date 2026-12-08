use serde::Serialize;

use super::stats::{mean, median};
use super::trips::{Outcome, Trip, outcomes_by};
use crate::models::Network;

/// Trips with a computed delay under this count are too few to conclude anything.
const MIN_TRIPS: usize = 5;

/// Early is under -1 minute, late is over +3 minutes, and anything between is on time.
const EARLY_BELOW: f64 = -1.0;
const LATE_ABOVE: f64 = 3.0;

/// The delay figures of a set of trips; the counts besides `trips_with_delay` stay out of the delay.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Figures {
    trips_with_delay: usize,
    mean_minutes: Option<f64>,
    median_minutes: Option<f64>,
    early_percent: Option<f64>,
    on_time_percent: Option<f64>,
    late_percent: Option<f64>,
    few_data: bool,
    not_passed: usize,
    no_data: usize,
}

impl Figures {
    pub fn of(outcomes: &[&Outcome]) -> Self {
        let delays: Vec<f64> = outcomes
            .iter()
            .filter_map(|outcome| match outcome {
                Outcome::Delay(minutes) => Some(*minutes),
                _ => None,
            })
            .collect();
        let count_of = |wanted: Outcome| outcomes.iter().filter(|outcome| ***outcome == wanted).count();
        let percent_of = |matching: fn(f64) -> bool| {
            (!delays.is_empty())
                .then(|| delays.iter().filter(|delay| matching(**delay)).count() as f64 * 100.0 / delays.len() as f64)
        };

        Self {
            trips_with_delay: delays.len(),
            mean_minutes: mean(&delays),
            median_minutes: median(&delays),
            early_percent: percent_of(|delay| delay < EARLY_BELOW),
            on_time_percent: percent_of(|delay| (EARLY_BELOW..=LATE_ABOVE).contains(&delay)),
            late_percent: percent_of(|delay| delay > LATE_ABOVE),
            few_data: delays.len() < MIN_TRIPS,
            not_passed: count_of(Outcome::NotPassed),
            no_data: count_of(Outcome::NoData),
        }
    }
}

/// Only the route totals count the passed trips with no timetable time, as no slot holds them.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteSummary {
    route: String,
    network: Network,
    #[serde(flatten)]
    figures: Figures,
    without_timetable: usize,
}

pub fn by_route(trips: &[Trip]) -> Vec<RouteSummary> {
    outcomes_by(trips, |trip| Some((trip.route.as_str(), trip.network)))
        .into_iter()
        .map(|((route, network), outcomes)| RouteSummary {
            route: route.to_owned(),
            network,
            without_timetable: outcomes
                .iter()
                .filter(|outcome| ***outcome == Outcome::PassedWithoutTimetable)
                .count(),
            figures: Figures::of(&outcomes),
        })
        .collect()
}
