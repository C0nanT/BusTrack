mod common;

use app::models::{Passage, PassageStatus, Stop};
use common::sao_paulo;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

/// A passage of `route` on `operating_on`, scheduled at 10:00 and passed `delay_minutes` later.
async fn delayed(stop: &Stop, trip: &str, route: &str, operating_on: Date, delay_minutes: i64) -> Passage {
    let scheduled = sao_paulo(&format!("{operating_on}T10:00:00")).timestamp();
    create!(Passage::factory() {
        stop: stop,
        trip_feed_id: trip,
        route_short_name: route,
        operating_on: operating_on,
        scheduled_at: Some(scheduled),
        passed_at: Some(Timestamp::from_second(scheduled.as_second() + delay_minutes * 60).unwrap()),
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn it_takes_the_median_delay_of_each_route_in_each_monday_to_sunday_week(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    delayed(&stop, "a", "670", date(2026, 12, 6), 10).await;
    delayed(&stop, "b", "670", date(2026, 12, 7), 2).await;
    delayed(&stop, "c", "670", date(2026, 12, 8), 4).await;
    delayed(&stop, "d", "5", date(2026, 12, 8), -1).await;

    app.get("/delays")
        .await
        .assert_inertia()
        .has_count("weekly", 3)
        .equals("weekly.0.weekStart", "2026-11-30")
        .equals("weekly.0.route", "670")
        .equals("weekly.0.medianMinutes", 10.0)
        .equals("weekly.0.trips", 1)
        .equals("weekly.1.weekStart", "2026-12-07")
        .equals("weekly.1.route", "5")
        .equals("weekly.1.medianMinutes", -1.0)
        .equals("weekly.2.weekStart", "2026-12-07")
        .equals("weekly.2.route", "670")
        .equals("weekly.2.medianMinutes", 3.0)
        .equals("weekly.2.trips", 2)
        .etc();
}

#[laravel::test]
async fn a_week_without_delayed_trips_is_left_out_instead_of_zero(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    delayed(&stop, "a", "670", date(2026, 11, 17), 5).await;
    create!(Passage::factory() {
        stop: &stop,
        trip_feed_id: "b",
        operating_on: date(2026, 11, 25),
        scheduled_at: Some(sao_paulo("2026-11-25T10:00:00").timestamp()),
        status: PassageStatus::NotPassed,
        passed_at: None::<Timestamp>,
    })
    .await
    .unwrap();
    delayed(&stop, "c", "670", date(2026, 12, 8), 1).await;

    app.get("/delays?from=2026-11-16")
        .await
        .assert_inertia()
        .has_count("weekly", 2)
        .equals("weekly.0.weekStart", "2026-11-16")
        .equals("weekly.1.weekStart", "2026-12-07")
        .etc();
}

#[laravel::test]
async fn the_weekly_series_follows_the_route_filter(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    delayed(&stop, "a", "670", date(2026, 12, 8), 4).await;
    delayed(&stop, "b", "5", date(2026, 12, 8), 1).await;

    app.get("/delays?route=5")
        .await
        .assert_inertia()
        .has_count("weekly", 1)
        .equals("weekly.0.route", "5")
        .etc();
}

#[laravel::test]
async fn the_weekly_series_is_empty_when_the_period_has_no_passages(app: Application) {
    Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));

    app.get("/delays").await.assert_inertia().has_count("weekly", 0).etc();
}
