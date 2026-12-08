mod common;

use app::models::{Passage, PassageOrigin, Prediction, Stop};
use common::sao_paulo;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

fn at(time: &str) -> Timestamp {
    sao_paulo(&format!("2026-12-08T{time}")).timestamp()
}

/// A trip of route 670 that passed the stop at 10:00:00.
async fn passed(stop: &Stop, trip: &str, origin: PassageOrigin) {
    create!(Passage::factory() {
        stop: stop,
        trip_feed_id: trip,
        operating_on: date(2026, 12, 8),
        scheduled_at: Some(at("09:58:00")),
        passed_at: Some(at("10:00:00")),
        origin: origin,
    })
    .await
    .unwrap();
}

/// A prediction observed at `observed`, saying the bus would arrive at `expected`.
async fn predicted(stop: &Stop, trip: &str, live: bool, observed: &str, expected: &str) {
    create!(Prediction::factory() {
        stop: stop,
        trip_feed_id: trip,
        operating_on: Some(date(2026, 12, 8)),
        live: live,
        observed_at: at(observed),
        expected_at: at(expected),
    })
    .await
    .unwrap();
}

#[laravel::test]
async fn live_predictions_fall_in_their_lead_time_band_and_the_ones_over_20_minutes_stay_out(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    passed(&stop, "a", PassageOrigin::Gps).await;
    predicted(&stop, "a", true, "09:58:30", "10:00:00").await; // 1.5 min ahead
    predicted(&stop, "a", true, "09:57:00", "10:00:00").await; // 3 min
    predicted(&stop, "a", true, "09:54:00", "10:00:00").await; // 6 min
    predicted(&stop, "a", true, "09:48:00", "10:00:00").await; // 12 min
    predicted(&stop, "a", true, "09:39:00", "10:00:00").await; // 21 min

    app.get("/delays")
        .await
        .assert_inertia()
        .has_count("liveReliability.bands", 4)
        .equals("liveReliability.bands.0.count", 1)
        .equals("liveReliability.bands.1.count", 1)
        .equals("liveReliability.bands.2.count", 1)
        .equals("liveReliability.bands.3.count", 1)
        .etc();
}

#[laravel::test]
async fn it_averages_the_signed_and_absolute_errors_of_a_band(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    passed(&stop, "a", PassageOrigin::Gps).await;
    predicted(&stop, "a", true, "09:57:00", "10:03:00").await; // bus 3 min early: +3
    predicted(&stop, "a", true, "09:56:30", "09:59:00").await; // bus 1 min late: -1
    predicted(&stop, "a", true, "09:56:00", "10:00:00").await; // exact: 0

    app.get("/delays")
        .await
        .assert_inertia()
        .equals("liveReliability.bands.1.count", 3)
        .equals("liveReliability.bands.1.meanErrorMinutes", 2.0 / 3.0)
        .equals("liveReliability.bands.1.meanAbsoluteErrorMinutes", 4.0 / 3.0)
        .etc();
}

#[laravel::test]
async fn predictions_that_are_not_live_stay_out(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    passed(&stop, "a", PassageOrigin::Gps).await;
    predicted(&stop, "a", false, "09:58:00", "10:00:00").await;
    predicted(&stop, "a", true, "09:58:00", "10:00:00").await;

    app.get("/delays")
        .await
        .assert_inertia()
        .equals("liveReliability.bands.0.count", 1)
        .etc();
}

#[laravel::test]
async fn it_counts_the_manual_trips_and_the_gps_only_ones(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    passed(&stop, "a", PassageOrigin::Manual).await;
    passed(&stop, "a", PassageOrigin::Gps).await;
    passed(&stop, "b", PassageOrigin::Gps).await;
    passed(&stop, "c", PassageOrigin::Gps).await;

    app.get("/delays")
        .await
        .assert_inertia()
        .equals("liveReliability.manualTrips", 1)
        .equals("liveReliability.gpsOnlyTrips", 2)
        .etc();
}

#[laravel::test]
async fn the_route_filter_applies_to_the_reliability(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    passed(&stop, "a", PassageOrigin::Gps).await;
    predicted(&stop, "a", true, "09:58:00", "10:00:00").await;

    app.get("/delays?route=999")
        .await
        .assert_inertia()
        .equals("liveReliability.bands.0.count", 0)
        .equals("liveReliability.gpsOnlyTrips", 0)
        .etc();
}
