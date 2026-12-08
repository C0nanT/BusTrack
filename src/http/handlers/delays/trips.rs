use std::collections::{BTreeMap, HashMap};

use laravel::time::Timestamp;
use laravel::time::civil::Date;

use super::stats::minutes_between;
use crate::models::{Network, Passage, PassageOrigin, PassageStatus};

/// What one trip of the day came to, settled from its passages.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Minutes between the timetable time and the real time; negative when the bus was early.
    Delay(f64),
    PassedWithoutTimetable,
    NotPassed,
    NoData,
}

/// Identifies one trip at the stop on one operating day.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct TripKey<'a> {
    pub network: Network,
    pub trip_feed_id: &'a str,
    pub operating_on: Date,
}

/// One trip at the stop on one operating day. A manual passage settles it over the GPS one.
#[derive(Clone, Debug)]
pub struct Trip {
    pub network: Network,
    pub trip_feed_id: String,
    pub origin: PassageOrigin,
    /// The real time at the stop, when the trip passed.
    pub passed_at: Option<Timestamp>,
    pub route: String,
    pub operating_on: Date,
    pub scheduled_at: Option<Timestamp>,
    pub outcome: Outcome,
}

impl Trip {
    pub fn key(&self) -> TripKey<'_> {
        TripKey {
            network: self.network,
            trip_feed_id: &self.trip_feed_id,
            operating_on: self.operating_on,
        }
    }

    fn settled_from(passage: &Passage) -> Self {
        let (passed_at, outcome) = match (passage.status, passage.passed_at, passage.scheduled_at) {
            (PassageStatus::NotPassed, ..) => (None, Outcome::NotPassed),
            (PassageStatus::Passed, Some(passed_at), Some(scheduled_at)) => (
                Some(passed_at),
                Outcome::Delay(minutes_between(scheduled_at, passed_at)),
            ),
            (PassageStatus::Passed, Some(passed_at), None) => (Some(passed_at), Outcome::PassedWithoutTimetable),
            (PassageStatus::Passed, None, _) | (PassageStatus::NoData, ..) => (None, Outcome::NoData),
        };

        Self {
            network: passage.network,
            trip_feed_id: passage.trip_feed_id.clone(),
            origin: passage.origin,
            passed_at,
            route: passage.route_short_name.clone(),
            operating_on: passage.operating_on,
            scheduled_at: passage.scheduled_at,
            outcome,
        }
    }
}

/// The stop's trips operating between `from` and `to`, whatever their network or route.
pub async fn load(stop_id: i64, from: Date, to: Date) -> laravel::Result<Vec<Trip>> {
    let passages = Passage::query()
        .filter(Passage::stop_id.eq(stop_id))
        .filter(Passage::operating_on.ge(from))
        .filter(Passage::operating_on.le(to))
        .get()
        .await?;

    let mut settled: HashMap<TripKey, &Passage> = HashMap::new();
    for passage in &passages {
        let key = TripKey {
            network: passage.network,
            trip_feed_id: &passage.trip_feed_id,
            operating_on: passage.operating_on,
        };
        let slot = settled.entry(key).or_insert(passage);
        if passage.origin == PassageOrigin::Manual {
            *slot = passage;
        }
    }

    let mut trips: Vec<Trip> = settled.into_values().map(Trip::settled_from).collect();
    trips.sort_by(|a, b| {
        (&a.route, a.network, a.operating_on, a.scheduled_at, &a.trip_feed_id).cmp(&(
            &b.route,
            b.network,
            b.operating_on,
            b.scheduled_at,
            &b.trip_feed_id,
        ))
    });

    Ok(trips)
}

/// The outcomes of the trips grouped under `key`; trips with no key are left out.
pub fn outcomes_by<'a, K: Ord>(
    trips: &'a [Trip],
    key: impl Fn(&'a Trip) -> Option<K>,
) -> BTreeMap<K, Vec<&'a Outcome>> {
    let mut groups: BTreeMap<K, Vec<&Outcome>> = BTreeMap::new();
    for trip in trips {
        if let Some(key) = key(trip) {
            groups.entry(key).or_default().push(&trip.outcome);
        }
    }
    groups
}
