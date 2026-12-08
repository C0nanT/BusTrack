use std::collections::HashMap;

use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Passage, PassageOrigin, PassageStatus};

/// What one trip of the day came to, settled from its passages.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Minutes between the timetable time and the real time; negative when the bus was early.
    Delay(f64),
    PassedWithoutTimetable,
    NotPassed,
    NoData,
}

/// One trip at the stop on one operating day. A manual passage settles it over the GPS one.
#[derive(Clone, Debug)]
pub struct Trip {
    pub trip_feed_id: String,
    pub origin: PassageOrigin,
    /// The real time at the stop, when the trip passed.
    pub passed_at: Option<Timestamp>,
    pub route: String,
    pub operating_on: Date,
    pub scheduled_at: Option<Timestamp>,
    pub outcome: Outcome,
}

/// The stop's trips operating between `from` and `to`, whatever their route.
pub async fn load(stop_id: i64, from: Date, to: Date) -> laravel::Result<Vec<Trip>> {
    let passages = Passage::query()
        .filter(Passage::stop_id.eq(stop_id))
        .filter(Passage::operating_on.ge(from))
        .filter(Passage::operating_on.le(to))
        .get()
        .await?;

    let mut settled: HashMap<(&str, Date), &Passage> = HashMap::new();
    for passage in &passages {
        let slot = settled
            .entry((passage.trip_feed_id.as_str(), passage.operating_on))
            .or_insert(passage);
        if passage.origin == PassageOrigin::Manual {
            *slot = passage;
        }
    }

    let mut trips: Vec<Trip> = settled.into_values().map(trip).collect();
    trips.sort_by(|a, b| (&a.route, a.operating_on, a.scheduled_at).cmp(&(&b.route, b.operating_on, b.scheduled_at)));

    Ok(trips)
}

fn trip(passage: &Passage) -> Trip {
    Trip {
        trip_feed_id: passage.trip_feed_id.clone(),
        origin: passage.origin,
        passed_at: passage.passed_at.filter(|_| passage.status == PassageStatus::Passed),
        route: passage.route_short_name.clone(),
        operating_on: passage.operating_on,
        scheduled_at: passage.scheduled_at,
        outcome: outcome(passage),
    }
}

fn outcome(passage: &Passage) -> Outcome {
    match (passage.status, passage.passed_at, passage.scheduled_at) {
        (PassageStatus::NotPassed, ..) => Outcome::NotPassed,
        (PassageStatus::Passed, Some(passed_at), Some(scheduled_at)) => {
            Outcome::Delay((passed_at.as_second() - scheduled_at.as_second()) as f64 / 60.0)
        }
        (PassageStatus::Passed, Some(_), None) => Outcome::PassedWithoutTimetable,
        (PassageStatus::Passed, None, _) | (PassageStatus::NoData, ..) => Outcome::NoData,
    }
}
