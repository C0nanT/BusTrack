use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{arrivals, delays, passages, source_requests, stops};

pub fn routes(route: &mut Router) {
    route.get("/", arrivals::index);
    route.get("/delays", delays::index);
    route.get("/source-requests", source_requests::index);
    resource!(stops);
    resource!(stops::hidden_routes::{store, destroy});
    resource!(stops::passages::{store});
    route.get("/stops/metropolitan/suggestions", stops::metropolitan_stops::index);
    route.get("/stops/metropolitan/{id}/lines", stops::metropolitan_stops::show);
    route.get("/stops/tiles/{column}/{row}", stops::tiles::show);
    resource!(passages);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
