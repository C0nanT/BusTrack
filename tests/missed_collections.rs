use app::models::{FailureReason, Outcome, Prediction, SourceRequest, Stop, Trigger};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;

fn sao_paulo(day: &str, time: &str) -> ZonedDateTime {
    format!("{day}T{time}-03:00[America/Sao_Paulo]").parse().unwrap()
}

async fn stop() -> Stop {
    create!(Stop::factory() { created_at: sao_paulo("2026-12-07", "08:00:00") })
        .await
        .unwrap()
}

async fn request(stop: &Stop, at: ZonedDateTime, trigger: Trigger) -> SourceRequest {
    create!(SourceRequest::factory() { stop: stop, started_at: at, trigger: trigger })
        .await
        .unwrap()
}

#[laravel::test]
async fn a_past_weekday_without_automatic_requests_is_listed_as_not_collected(app: Application) {
    let stop = stop().await;
    app.travel_to(sao_paulo("2026-12-09", "13:00:00"));

    app.get("/source-requests?day=2026-12-08")
        .await
        .assert_inertia()
        .has_count("missedCollections", 1)
        .equals("missedCollections.0.date", "2026-12-08")
        .equals("missedCollections.0.stopId", stop.id)
        .equals("missedCollections.0.stopName", stop.name.clone())
        .etc();
}

#[laravel::test]
async fn the_default_view_lists_every_recent_missed_day_once_the_window_has_ended(app: Application) {
    stop().await;
    app.travel_to(sao_paulo("2026-12-09", "13:00:00"));

    app.get("/source-requests")
        .await
        .assert_inertia()
        .has_count("missedCollections", 3)
        .equals("missedCollections.0.date", "2026-12-09")
        .equals("missedCollections.2.date", "2026-12-07")
        .etc();
}

#[laravel::test]
async fn today_is_not_listed_before_the_window_ends(app: Application) {
    stop().await;
    app.travel_to(sao_paulo("2026-12-09", "11:30:00"));

    app.get("/source-requests?day=2026-12-09")
        .await
        .assert_inertia()
        .has_count("missedCollections", 0)
        .etc();
}

#[laravel::test]
async fn weekends_are_not_listed(app: Application) {
    stop().await;
    app.travel_to(sao_paulo("2026-12-14", "13:00:00"));

    for day in ["2026-12-12", "2026-12-13"] {
        app.get(format!("/source-requests?day={day}"))
            .await
            .assert_inertia()
            .has_count("missedCollections", 0)
            .etc();
    }
}

#[laravel::test]
async fn a_day_with_failed_automatic_requests_is_not_listed(app: Application) {
    let stop = stop().await;
    create!(SourceRequest::factory() {
        stop: &stop,
        started_at: sao_paulo("2026-12-08", "11:00:00"),
        trigger: Trigger::Automatic,
        outcome: Outcome::Failure,
        failure_reason: Some(FailureReason::Timeout),
        trips_count: None::<i32>,
    })
    .await
    .unwrap();
    app.travel_to(sao_paulo("2026-12-09", "13:00:00"));

    app.get("/source-requests?day=2026-12-08")
        .await
        .assert_inertia()
        .has_count("missedCollections", 0)
        .etc();
}

#[laravel::test]
async fn requests_outside_the_window_do_not_count_as_collection(app: Application) {
    let stop = stop().await;
    request(&stop, sao_paulo("2026-12-08", "15:00:00"), Trigger::Automatic).await;
    app.travel_to(sao_paulo("2026-12-09", "13:00:00"));

    app.get("/source-requests?day=2026-12-08")
        .await
        .assert_inertia()
        .has_count("missedCollections", 1)
        .etc();
}

#[laravel::test]
async fn an_adhoc_query_inside_the_window_does_not_count_as_collection(app: Application) {
    let stop = stop().await;
    request(&stop, sao_paulo("2026-12-08", "11:20:00"), Trigger::Adhoc).await;
    app.travel_to(sao_paulo("2026-12-09", "13:00:00"));

    app.get("/source-requests?day=2026-12-08")
        .await
        .assert_inertia()
        .has_count("missedCollections", 1)
        .etc();
}

#[laravel::test]
async fn automatic_predictions_from_a_reused_query_count_as_collection(app: Application) {
    let stop = stop().await;
    let adhoc = request(&stop, sao_paulo("2026-12-08", "11:20:00"), Trigger::Adhoc).await;
    create!(Prediction::factory() {
        stop: &stop,
        source_request: &adhoc,
        observed_at: sao_paulo("2026-12-08", "11:20:20"),
        trigger: Trigger::Automatic,
    })
    .await
    .unwrap();
    app.travel_to(sao_paulo("2026-12-09", "13:00:00"));

    app.get("/source-requests?day=2026-12-08")
        .await
        .assert_inertia()
        .has_count("missedCollections", 0)
        .etc();
}

#[laravel::test]
async fn days_before_the_stop_existed_are_not_listed(app: Application) {
    stop().await;
    app.travel_to(sao_paulo("2026-12-09", "13:00:00"));

    app.get("/source-requests?day=2026-12-04")
        .await
        .assert_inertia()
        .has_count("missedCollections", 0)
        .etc();
}

#[laravel::test]
async fn the_stop_filter_limits_missed_collections(app: Application) {
    stop().await;
    let other = stop().await;
    app.travel_to(sao_paulo("2026-12-09", "13:00:00"));

    app.get(format!("/source-requests?day=2026-12-08&stop={}", other.id))
        .await
        .assert_inertia()
        .has_count("missedCollections", 1)
        .equals("missedCollections.0.stopId", other.id)
        .etc();
}
