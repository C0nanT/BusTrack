use laravel::time::Timestamp;
use serde::Serialize;

use super::summary::Figures;
use super::trips::{Trip, outcomes_by};
use crate::models::Network;
use crate::services::mobilibus::TIMEZONE;

const SLOT_MINUTES: i8 = 15;

/// One route's trips scheduled within one 15-minute slot of the day.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Slot {
    route: String,
    network: Network,
    /// Start of the slot in São Paulo time, like `11:15`.
    starts_at: String,
    #[serde(flatten)]
    figures: Figures,
}

/// Trips without a timetable time have no slot, so they only show in the route totals.
pub fn by_route_and_slot(trips: &[Trip]) -> Vec<Slot> {
    outcomes_by(trips, |trip| {
        let starts_at = slot_start(trip.scheduled_at?)?;
        Some((trip.route.as_str(), trip.network, starts_at))
    })
    .into_iter()
    .map(|((route, network, starts_at), outcomes)| Slot {
        route: route.to_owned(),
        network,
        starts_at,
        figures: Figures::of(&outcomes),
    })
    .collect()
}

fn slot_start(scheduled_at: Timestamp) -> Option<String> {
    let local = scheduled_at.in_tz(TIMEZONE).ok()?;
    Some(format!(
        "{:02}:{:02}",
        local.hour(),
        local.minute() / SLOT_MINUTES * SLOT_MINUTES
    ))
}
