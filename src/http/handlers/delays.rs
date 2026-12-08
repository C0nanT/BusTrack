mod reliability;
mod slots;
mod summary;
mod trips;
mod weekly;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::Stop;
use crate::services::mobilibus::TIMEZONE;

/// The period ends today and starts this many days earlier: four whole weeks.
const DEFAULT_PERIOD_DAYS: i32 = 27;

#[laravel::query]
pub struct Filters {
    stop: Option<i64>,
    route: Option<String>,
    from: Option<Date>,
    to: Option<Date>,
}

/// The filters in force once the defaults are filled in.
#[derive(Serialize)]
struct AppliedFilters {
    stop: Option<i64>,
    route: Option<String>,
    from: Date,
    to: Date,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StopOption {
    id: i64,
    name: String,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let today = laravel::now().in_tz(TIMEZONE)?.date();
    let to = filters.to.unwrap_or(today);
    let from = match filters.from {
        Some(from) => from,
        None => today.checked_sub(DEFAULT_PERIOD_DAYS.days())?,
    };
    let route = filters.route.filter(|route| !route.is_empty());

    let stops: Vec<StopOption> = Stop::query()
        .order_by(Stop::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|stop| StopOption {
            id: stop.id,
            name: stop.name,
        })
        .collect();
    let stop = filters.stop.or_else(|| stops.first().map(|stop| stop.id));

    let mut trips = match stop {
        Some(stop) => trips::load(stop, from, to).await?,
        None => Vec::new(),
    };
    let mut routes: Vec<String> = trips.iter().map(|trip| trip.route.clone()).collect();
    routes.dedup();
    trips.retain(|trip| route.as_ref().is_none_or(|route| *route == trip.route));

    let live_reliability = match stop {
        Some(stop) => reliability::of_live(stop, from, to, &trips).await?,
        None => reliability::LiveReliability::default(),
    };
    let filters = AppliedFilters { stop, route, from, to };

    Ok(inertia::render(
        "Delays/Index",
        props! {
            stops,
            routes,
            filters,
            summary => summary::by_route(&trips),
            weekly => weekly::by_week(&trips),
            liveReliability => live_reliability,
            slots => slots::by_route_and_slot(&trips),
        },
    ))
}
