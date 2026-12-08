mod filters;
mod reliability;
mod slots;
mod stats;
mod summary;
mod trips;
mod weekly;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Network, Stop};
use filters::Filters;

#[derive(Serialize)]
struct RouteOption {
    network: Network,
    route: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StopOption {
    id: i64,
    name: String,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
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
    let stop_ids: Vec<i64> = stops.iter().map(|stop| stop.id).collect();
    let filters = filters.apply(&stop_ids)?;

    let mut trips = match filters.stop {
        Some(stop) => trips::load(stop, filters.from, filters.to).await?,
        None => Vec::new(),
    };
    let mut routes: Vec<RouteOption> = trips
        .iter()
        .map(|trip| RouteOption {
            network: trip.network,
            route: trip.route.clone(),
        })
        .collect();
    routes.dedup_by(|a, b| (a.network, &a.route) == (b.network, &b.route));
    trips.retain(|trip| {
        filters
            .route
            .as_ref()
            .is_none_or(|route| *route == trip.route && filters.network == trip.network)
    });

    let live_reliability = match filters.stop {
        Some(stop) => reliability::of_live(stop, filters.from, filters.to, &trips).await?,
        None => reliability::LiveReliability::default(),
    };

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
