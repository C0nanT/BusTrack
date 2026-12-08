use std::collections::BTreeMap;

use serde::Serialize;

use super::trips::{Outcome, Trip};

/// One route's delay over the period; the counts besides `trips_with_delay` stay out of the delay.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteSummary {
    route: String,
    trips_with_delay: usize,
    mean_minutes: Option<f64>,
    median_minutes: Option<f64>,
    not_passed: usize,
    no_data: usize,
    without_timetable: usize,
}

pub fn by_route(trips: &[Trip]) -> Vec<RouteSummary> {
    let mut routes: BTreeMap<&str, Vec<&Outcome>> = BTreeMap::new();
    for trip in trips {
        routes.entry(trip.route.as_str()).or_default().push(&trip.outcome);
    }

    routes
        .into_iter()
        .map(|(route, outcomes)| summarize(route, &outcomes))
        .collect()
}

fn summarize(route: &str, outcomes: &[&Outcome]) -> RouteSummary {
    let mut delays: Vec<f64> = outcomes
        .iter()
        .filter_map(|outcome| match outcome {
            Outcome::Delay(minutes) => Some(*minutes),
            _ => None,
        })
        .collect();
    delays.sort_by(f64::total_cmp);
    let count_of = |wanted: Outcome| outcomes.iter().filter(|outcome| ***outcome == wanted).count();

    RouteSummary {
        route: route.to_owned(),
        trips_with_delay: delays.len(),
        mean_minutes: (!delays.is_empty()).then(|| delays.iter().sum::<f64>() / delays.len() as f64),
        median_minutes: median(&delays),
        not_passed: count_of(Outcome::NotPassed),
        no_data: count_of(Outcome::NoData),
        without_timetable: count_of(Outcome::PassedWithoutTimetable),
    }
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
