mod common;

use app::models::{FailureReason, Network, Outcome, SourceRequest, Stop, Trigger};
use common::sao_paulo;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;

async fn request_at(stop: &Stop, at: ZonedDateTime) -> SourceRequest {
    create!(SourceRequest::factory() { stop: stop, started_at: at })
        .await
        .unwrap()
}

#[laravel::test]
async fn requests_are_listed_from_newest_to_oldest(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    let oldest = request_at(&stop, sao_paulo("2026-12-07T11:00:00")).await;
    let newest = request_at(&stop, sao_paulo("2026-12-07T11:02:00")).await;
    let middle = request_at(&stop, sao_paulo("2026-12-07T11:01:00")).await;

    app.get("/source-requests")
        .await
        .assert_inertia()
        .component("SourceRequests/Index")
        .has_count("requests.data", 3)
        .equals("requests.data.0.id", newest.id)
        .equals("requests.data.1.id", middle.id)
        .equals("requests.data.2.id", oldest.id)
        .etc();
}

#[laravel::test]
async fn a_lookup_made_while_registering_a_stop_is_listed_without_a_stop(app: Application) {
    create!(SourceRequest::factory() {
        stop_id: None::<i64>,
        endpoint: "https://mobilibus.com/api/stops",
        trips_count: None::<i32>,
    })
    .await
    .unwrap();

    app.get("/source-requests")
        .await
        .assert_inertia()
        .has_count("requests.data", 1)
        .equals("requests.data.0.stopName", serde_json::Value::Null)
        .etc();
}

#[laravel::test]
async fn each_request_shows_its_outcome_reason_duration_and_trigger(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    create!(SourceRequest::factory() {
        stop: &stop,
        outcome: Outcome::Failure,
        failure_reason: Some(FailureReason::Http),
        http_status: Some(503),
        trigger: Trigger::Automatic,
        duration_ms: 340,
        trips_count: None::<i32>,
    })
    .await
    .unwrap();

    app.get("/source-requests")
        .await
        .assert_inertia()
        .first("requests.data", |row| {
            row.equals("stopName", stop.name.clone())
                .equals("outcome", "failure")
                .equals("failureReason", "http")
                .equals("httpStatus", 503)
                .equals("trigger", "automatic")
                .equals("durationMs", 340)
                .has("startedAt")
                .has("endpoint")
                .etc()
        })
        .etc();
}

#[laravel::test]
async fn requests_are_paginated(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    for minute in 0..30 {
        request_at(&stop, sao_paulo(&format!("2026-12-07T11:{minute:02}:00"))).await;
    }

    app.get("/source-requests")
        .await
        .assert_inertia()
        .has_count("requests.data", 25)
        .equals("requests.last_page", 2)
        .etc();
}

#[laravel::test]
async fn requests_can_be_filtered_by_day_in_sao_paulo_time(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    request_at(&stop, sao_paulo("2026-12-06T23:30:00")).await;
    request_at(&stop, sao_paulo("2026-12-07T00:30:00")).await;
    request_at(&stop, sao_paulo("2026-12-07T23:30:00")).await;
    request_at(&stop, sao_paulo("2026-12-08T00:30:00")).await;

    app.get("/source-requests?day=2026-12-07")
        .await
        .assert_inertia()
        .has_count("requests.data", 2)
        .etc();
}

#[laravel::test]
async fn requests_can_be_filtered_by_stop(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    let other = Stop::factory().create().await.unwrap();
    request_at(&stop, sao_paulo("2026-12-07T11:00:00")).await;
    request_at(&other, sao_paulo("2026-12-07T11:01:00")).await;
    request_at(&other, sao_paulo("2026-12-07T11:02:00")).await;

    app.get(format!("/source-requests?stop={}", other.id))
        .await
        .assert_inertia()
        .has_count("requests.data", 2)
        .has_count("stops", 2)
        .etc();
}

#[laravel::test]
async fn requests_can_be_limited_to_failures(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    request_at(&stop, sao_paulo("2026-12-07T11:00:00")).await;
    create!(SourceRequest::factory() {
        stop: &stop,
        outcome: Outcome::Failure,
        failure_reason: Some(FailureReason::Timeout),
    })
    .await
    .unwrap();

    app.get("/source-requests?only_failures=true")
        .await
        .assert_inertia()
        .has_count("requests.data", 1)
        .equals("requests.data.0.outcome", "failure")
        .etc();
}

#[laravel::test]
async fn each_request_shows_its_network_and_the_list_filters_by_it(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    create!(SourceRequest::factory() { stop: &stop, network: Network::Sim })
        .await
        .unwrap();
    create!(SourceRequest::factory() { stop: &stop, network: Network::Metropolitan })
        .await
        .unwrap();

    app.get("/source-requests")
        .await
        .assert_inertia()
        .has_count("requests.data", 2)
        .etc();

    app.get("/source-requests?network=metropolitan")
        .await
        .assert_inertia()
        .has_count("requests.data", 1)
        .equals("requests.data.0.network", "metropolitan")
        .etc();

    app.get("/source-requests?network=sim")
        .await
        .assert_inertia()
        .has_count("requests.data", 1)
        .equals("requests.data.0.network", "sim")
        .etc();
}
