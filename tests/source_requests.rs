use app::models::{FailureReason, Outcome, SourceRequest, Stop, Trigger};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;

fn sao_paulo(day: &str, time: &str) -> ZonedDateTime {
    format!("{day}T{time}-03:00[America/Sao_Paulo]").parse().unwrap()
}

async fn request_at(stop: &Stop, at: ZonedDateTime) -> SourceRequest {
    create!(SourceRequest::factory() { stop: stop, started_at: at })
        .await
        .unwrap()
}

#[laravel::test]
async fn requests_are_listed_from_newest_to_oldest(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    let oldest = request_at(&stop, sao_paulo("2026-12-07", "11:00:00")).await;
    let newest = request_at(&stop, sao_paulo("2026-12-07", "11:02:00")).await;
    let middle = request_at(&stop, sao_paulo("2026-12-07", "11:01:00")).await;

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
        request_at(&stop, sao_paulo("2026-12-07", &format!("11:{minute:02}:00"))).await;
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
    request_at(&stop, sao_paulo("2026-12-06", "23:30:00")).await;
    request_at(&stop, sao_paulo("2026-12-07", "00:30:00")).await;
    request_at(&stop, sao_paulo("2026-12-07", "23:30:00")).await;
    request_at(&stop, sao_paulo("2026-12-08", "00:30:00")).await;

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
    request_at(&stop, sao_paulo("2026-12-07", "11:00:00")).await;
    request_at(&other, sao_paulo("2026-12-07", "11:01:00")).await;
    request_at(&other, sao_paulo("2026-12-07", "11:02:00")).await;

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
    request_at(&stop, sao_paulo("2026-12-07", "11:00:00")).await;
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
