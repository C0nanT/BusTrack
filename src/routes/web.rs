use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{arrivals, source_requests, stops};

pub fn routes(route: &mut Router) {
    route.get("/", arrivals::index);
    route.get("/source-requests", source_requests::index);
    resource!(stops);
    resource!(stops::hidden_routes::{store, destroy});

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
