use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{arrivals, stops};

pub fn routes(route: &mut Router) {
    route.get("/", arrivals::index);
    resource!(stops);
    resource!(stops::hidden_routes::{store, destroy});

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
