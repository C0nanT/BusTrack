use std::collections::BTreeMap;

use serde::Serialize;

use super::trips::{Outcome, Trip};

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
    without_timetable: usize,
}

impl Figures {
    pub fn of(outcomes: &[&Outcome]) -> Self {
        let mut delays: Vec<f64> = outcomes
            .iter()
            .filter_map(|outcome| match outcome {
                Outcome::Delay(minutes) => Some(*minutes),
                _ => None,
            })
            .collect();
        delays.sort_by(f64::total_cmp);
        let count_of = |wanted: Outcome| outcomes.iter().filter(|outcome| ***outcome == wanted).count();
        let percent_of = |matching: fn(f64) -> bool| {
            (!delays.is_empty())
                .then(|| delays.iter().filter(|delay| matching(**delay)).count() as f64 * 100.0 / delays.len() as f64)
        };

        Self {
            trips_with_delay: delays.len(),
            mean_minutes: (!delays.is_empty()).then(|| delays.iter().sum::<f64>() / delays.len() as f64),
            median_minutes: median(&delays),
            early_percent: percent_of(|delay| delay < EARLY_BELOW),
            on_time_percent: percent_of(|delay| (EARLY_BELOW..=LATE_ABOVE).contains(&delay)),
            late_percent: percent_of(|delay| delay > LATE_ABOVE),
            few_data: delays.len() < MIN_TRIPS,
            not_passed: count_of(Outcome::NotPassed),
            no_data: count_of(Outcome::NoData),
            without_timetable: count_of(Outcome::PassedWithoutTimetable),
        }
    }
}

#[derive(Serialize)]
pub struct RouteSummary {
    route: String,
    #[serde(flatten)]
    figures: Figures,
}

pub fn by_route(trips: &[Trip]) -> Vec<RouteSummary> {
    let mut routes: BTreeMap<&str, Vec<&Outcome>> = BTreeMap::new();
    for trip in trips {
        routes.entry(trip.route.as_str()).or_default().push(&trip.outcome);
    }

    routes
        .into_iter()
        .map(|(route, outcomes)| RouteSummary {
            route: route.to_owned(),
            figures: Figures::of(&outcomes),
        })
        .collect()
}

/// `sorted` ascending.
pub fn median(sorted: &[f64]) -> Option<f64> {
    let middle = sorted.len() / 2;
    match sorted.len() {
        0 => None,
        len if len % 2 == 1 => Some(sorted[middle]),
        _ => Some((sorted[middle - 1] + sorted[middle]) / 2.0),
    }
}
