use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{arrivals, delays, passages, source_requests, ticen};

pub fn routes(route: &mut Router) {
    route.get("/", arrivals::index);
    route.get("/ticen", ticen::index);
    route.get("/delays", delays::index);
    route.get("/source-requests", source_requests::index);
    resource!(passages::{index});

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
