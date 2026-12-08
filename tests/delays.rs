mod common;

use app::models::{Passage, PassageOrigin, PassageStatus, Stop};
use common::sao_paulo;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};

fn at(time: &str) -> Timestamp {
    sao_paulo(&format!("2026-12-08T{time}")).timestamp()
}

/// A GPS passage of a 670 trip scheduled at 10:00 that passed `delay` seconds later.
async fn passed(stop: &Stop, trip: &str, delay: i64) -> Passage {
    let scheduled = at("10:00:00");
    create!(Passage::factory() {
        stop: stop,
        trip_feed_id: trip,
        operating_on: date(2026, 12, 8),
        scheduled_at: Some(scheduled),
        passed_at: Some(Timestamp::from_second(scheduled.as_second() + delay).unwrap()),
    })
    .await
    .unwrap()
}

async fn with_status(stop: &Stop, trip: &str, status: PassageStatus, scheduled: Option<Timestamp>) -> Passage {
    create!(Passage::factory() {
        stop: stop,
        trip_feed_id: trip,
        operating_on: date(2026, 12, 8),
        scheduled_at: scheduled,
        status: status,
        passed_at: None::<Timestamp>,
    })
    .await
    .unwrap()
}

async fn on_day(stop: &Stop, trip: &str, route: &str, operating_on: Date) -> Passage {
    create!(Passage::factory() {
        stop: stop,
        trip_feed_id: trip,
        route_short_name: route,
        operating_on: operating_on,
        scheduled_at: Some(at("10:00:00")),
        passed_at: Some(at("10:02:00")),
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn it_averages_and_takes_the_median_of_the_delays_of_each_route(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    for (trip, seconds) in [("a", 60), ("b", 120), ("c", 180), ("d", 600)] {
        passed(&stop, trip, seconds).await;
    }
    for (trip, seconds) in [("e", -120), ("f", 0)] {
        create!(Passage::factory() {
            stop: &stop,
            trip_feed_id: trip,
            route_short_name: "5",
            operating_on: date(2026, 12, 8),
            scheduled_at: Some(at("10:00:00")),
            passed_at: Some(Timestamp::from_second(at("10:00:00").as_second() + seconds).unwrap()),
        })
        .await
        .unwrap();
    }

    app.get("/delays")
        .await
        .assert_inertia()
        .has_count("summary", 2)
        .equals("summary.0.route", "5")
        .equals("summary.0.tripsWithDelay", 2)
        .equals("summary.0.meanMinutes", -1.0)
        .equals("summary.0.medianMinutes", -1.0)
        .equals("summary.1.route", "670")
        .equals("summary.1.tripsWithDelay", 4)
        .equals("summary.1.meanMinutes", 4.0)
        .equals("summary.1.medianMinutes", 2.5)
        .etc();
}

#[laravel::test]
async fn a_manual_passage_wins_over_the_gps_one_of_the_same_trip(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    passed(&stop, "a", 600).await;
    create!(Passage::factory() {
        stop: &stop,
        trip_feed_id: "a",
        operating_on: date(2026, 12, 8),
        scheduled_at: Some(at("10:00:00")),
        passed_at: Some(at("10:01:00")),
        origin: PassageOrigin::Manual,
    })
    .await
    .unwrap();

    app.get("/delays")
        .await
        .assert_inertia()
        .equals("summary.0.tripsWithDelay", 1)
        .equals("summary.0.meanMinutes", 1.0)
        .etc();
}

#[laravel::test]
async fn trips_that_did_not_pass_or_lack_data_or_a_timetable_stay_out_of_the_delay(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    passed(&stop, "a", 120).await;
    with_status(&stop, "b", PassageStatus::NotPassed, Some(at("10:30:00"))).await;
    with_status(&stop, "c", PassageStatus::NoData, Some(at("10:40:00"))).await;
    with_status(&stop, "d", PassageStatus::NoData, Some(at("10:50:00"))).await;
    create!(Passage::factory() {
        stop: &stop,
        trip_feed_id: "e",
        operating_on: date(2026, 12, 8),
        scheduled_at: None::<Timestamp>,
        passed_at: Some(at("11:00:00")),
    })
    .await
    .unwrap();

    app.get("/delays")
        .await
        .assert_inertia()
        .equals("summary.0.tripsWithDelay", 1)
        .equals("summary.0.meanMinutes", 2.0)
        .equals("summary.0.notPassed", 1)
        .equals("summary.0.noData", 2)
        .equals("summary.0.withoutTimetable", 1)
        .etc();
}

#[laravel::test]
async fn a_route_with_no_computed_delay_has_no_mean_or_median(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    with_status(&stop, "a", PassageStatus::NotPassed, Some(at("10:30:00"))).await;

    app.get("/delays")
        .await
        .assert_inertia()
        .equals("summary.0.tripsWithDelay", 0)
        .equals("summary.0.meanMinutes", None::<f64>)
        .equals("summary.0.medianMinutes", None::<f64>)
        .etc();
}

#[laravel::test]
async fn the_default_filters_are_the_first_stop_and_the_last_four_weeks(app: Application) {
    let first = Stop::factory().create().await.unwrap();
    let other = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    on_day(&first, "a", "670", date(2026, 11, 11)).await;
    on_day(&first, "b", "670", date(2026, 11, 10)).await;
    on_day(&other, "c", "670", date(2026, 12, 8)).await;

    app.get("/delays")
        .await
        .assert_inertia()
        .equals("filters.stop", first.id)
        .equals("filters.route", None::<String>)
        .equals("filters.from", "2026-11-11")
        .equals("filters.to", "2026-12-08")
        .has_count("stops", 2)
        .equals("summary.0.tripsWithDelay", 1)
        .etc();
}

#[laravel::test]
async fn the_stop_route_and_period_filters_narrow_the_summary(app: Application) {
    let first = Stop::factory().create().await.unwrap();
    let other = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    on_day(&other, "a", "670", date(2026, 12, 1)).await;
    on_day(&other, "b", "670", date(2026, 12, 2)).await;
    on_day(&other, "c", "670", date(2026, 12, 5)).await;
    on_day(&other, "d", "5", date(2026, 12, 2)).await;
    on_day(&first, "e", "670", date(2026, 12, 2)).await;

    app.get(format!(
        "/delays?stop={}&route=670&from=2026-12-02&to=2026-12-04",
        other.id
    ))
    .await
    .assert_inertia()
    .equals("filters.stop", other.id)
    .equals("filters.route", "670")
    .has_count("summary", 1)
    .equals("summary.0.route", "670")
    .equals("summary.0.tripsWithDelay", 1)
    .has_count("routes", 2)
    .equals("routes.0.route", "5")
    .equals("routes.1.route", "670")
    .etc();
}

#[laravel::test]
async fn a_period_that_ends_before_it_starts_loses_its_end(app: Application) {
    Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));

    app.get("/delays?from=2026-12-05&to=2026-12-01")
        .await
        .assert_inertia()
        .equals("filters.from", "2026-12-05")
        .equals("filters.to", "2026-12-08")
        .etc();
}

#[laravel::test]
async fn a_period_over_366_days_loses_its_end_but_366_days_is_allowed(app: Application) {
    Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));

    app.get("/delays?from=2025-12-01&to=2026-12-07")
        .await
        .assert_inertia()
        .equals("filters.to", "2026-12-08")
        .etc();
    app.get("/delays?from=2025-12-02&to=2026-12-03")
        .await
        .assert_inertia()
        .equals("filters.to", "2026-12-03")
        .etc();
}

#[laravel::test]
async fn the_default_start_is_four_weeks_before_a_given_end(app: Application) {
    Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));

    app.get("/delays?to=2026-06-30")
        .await
        .assert_inertia()
        .equals("filters.from", "2026-06-03")
        .etc();
}

#[laravel::test]
async fn it_answers_empty_when_the_period_has_no_passages(app: Application) {
    Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));

    app.get("/delays")
        .await
        .assert_inertia()
        .has_count("summary", 0)
        .has_count("routes", 0)
        .etc();
}

#[laravel::test]
async fn it_answers_empty_when_there_are_no_stops(app: Application) {
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));

    app.get("/delays")
        .await
        .assert_inertia()
        .has_count("summary", 0)
        .equals("filters.stop", None::<i64>)
        .etc();
}
