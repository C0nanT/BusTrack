use std::collections::BTreeMap;

use serde::Serialize;

use super::summary::Figures;
use super::trips::{Outcome, Trip};
use crate::services::mobilibus::TIMEZONE;

const SLOT_MINUTES: i8 = 15;

/// One route's trips scheduled within one 15-minute slot of the day.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Slot {
    route: String,
    /// Start of the slot in São Paulo time, like `11:15`.
    starts_at: String,
    #[serde(flatten)]
    figures: Figures,
}

/// Trips without a timetable time have no slot, so they only show in the route totals.
pub fn by_route_and_slot(trips: &[Trip]) -> Vec<Slot> {
    let mut slots: BTreeMap<(&str, String), Vec<&Outcome>> = BTreeMap::new();
    for trip in trips {
        if let Some(starts_at) = trip.scheduled_at.and_then(slot_start) {
            slots
                .entry((trip.route.as_str(), starts_at))
                .or_default()
                .push(&trip.outcome);
        }
    }

    slots
        .into_iter()
        .map(|((route, starts_at), outcomes)| Slot {
            route: route.to_owned(),
            starts_at,
            figures: Figures::of(&outcomes),
        })
        .collect()
}

fn slot_start(scheduled_at: laravel::time::Timestamp) -> Option<String> {
    let local = scheduled_at.in_tz(TIMEZONE).ok()?;
    Some(format!(
        "{:02}:{:02}",
        local.hour(),
        local.minute() / SLOT_MINUTES * SLOT_MINUTES
    ))
}
