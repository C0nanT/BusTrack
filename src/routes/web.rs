use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{arrivals, source_requests};

pub fn routes(route: &mut Router) {
    route.get("/", arrivals::index);
    route.get("/source-requests", source_requests::index);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
