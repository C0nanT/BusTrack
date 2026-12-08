mod common;

use app::models::{Passage, Stop};
use common::sao_paulo;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

fn at(time: &str) -> Timestamp {
    sao_paulo(&format!("2026-12-08T{time}")).timestamp()
}

/// A GPS passage of a 670 trip scheduled at `scheduled` that passed `delay` seconds later.
async fn passed(stop: &Stop, trip: &str, scheduled: &str, delay: i64) -> Passage {
    let scheduled = at(scheduled);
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

#[laravel::test]
async fn trips_fall_in_the_15_minute_slot_of_their_timetable_time_including_the_edges(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T15:00:00"));
    passed(&stop, "a", "10:59:59", 0).await;
    passed(&stop, "b", "11:00:00", 0).await;
    passed(&stop, "c", "11:14:59", 0).await;
    passed(&stop, "d", "11:15:00", 0).await;

    app.get("/delays")
        .await
        .assert_inertia()
        .has_count("slots", 3)
        .equals("slots.0.startsAt", "10:45")
        .equals("slots.0.tripsWithDelay", 1)
        .equals("slots.1.startsAt", "11:00")
        .equals("slots.1.tripsWithDelay", 2)
        .equals("slots.2.startsAt", "11:15")
        .equals("slots.2.tripsWithDelay", 1)
        .etc();
}

#[laravel::test]
async fn the_percentages_respect_the_limits_of_minus_one_and_plus_three_minutes(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T15:00:00"));
    for (trip, seconds) in [("a", -61), ("b", -60), ("c", 180), ("d", 181)] {
        passed(&stop, trip, "11:00:00", seconds).await;
    }

    app.get("/delays")
        .await
        .assert_inertia()
        .equals("slots.0.earlyPercent", 25.0)
        .equals("slots.0.onTimePercent", 50.0)
        .equals("slots.0.latePercent", 25.0)
        .equals("summary.0.earlyPercent", 25.0)
        .equals("summary.0.onTimePercent", 50.0)
        .equals("summary.0.latePercent", 25.0)
        .etc();
}

#[laravel::test]
async fn few_data_is_flagged_below_five_trips_with_a_delay_and_clears_from_five(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T15:00:00"));
    for trip in ["a", "b", "c", "d"] {
        passed(&stop, trip, "11:00:00", 60).await;
    }
    passed(&stop, "e", "11:15:00", 60).await;

    app.get("/delays")
        .await
        .assert_inertia()
        .equals("slots.0.fewData", true)
        .equals("summary.0.fewData", false)
        .etc();

    passed(&stop, "f", "11:00:00", 60).await;

    app.get("/delays")
        .await
        .assert_inertia()
        .equals("slots.0.tripsWithDelay", 5)
        .equals("slots.0.fewData", false)
        .equals("slots.1.fewData", true)
        .equals("summary.0.fewData", false)
        .etc();
}
