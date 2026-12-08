mod common;

use app::models::{Network, Passage, PassageStatus, Prediction, Stop};
use common::sao_paulo;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

fn at(time: &str) -> Timestamp {
    sao_paulo(&format!("2026-12-08T{time}")).timestamp()
}

/// A passage of route 670 on `network`, scheduled at 10:00 and passed `delay` seconds later.
async fn passed(stop: &Stop, network: Network, trip: &str, delay: i64) {
    let scheduled = at("10:00:00");
    create!(Passage::factory() {
        stop: stop,
        network: network,
        trip_feed_id: trip,
        route_short_name: "670",
        operating_on: date(2026, 12, 8),
        scheduled_at: Some(scheduled),
        passed_at: Some(Timestamp::from_second(scheduled.as_second() + delay).unwrap()),
    })
    .await
    .unwrap();
}

#[laravel::test]
async fn sim_and_metropolitan_routes_of_the_same_number_stay_apart(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    passed(&stop, Network::Sim, "same-id", 60).await;
    passed(&stop, Network::Metropolitan, "same-id", 600).await;

    app.get("/delays")
        .await
        .assert_inertia()
        .has_count("summary", 2)
        .equals("summary.0.network", "sim")
        .equals("summary.0.tripsWithDelay", 1)
        .equals("summary.0.meanMinutes", 1.0)
        .equals("summary.1.network", "metropolitan")
        .equals("summary.1.tripsWithDelay", 1)
        .equals("summary.1.meanMinutes", 10.0)
        .has_count("routes", 2)
        .has_count("slots", 2)
        .has_count("weekly", 2)
        .etc();
}

#[laravel::test]
async fn the_route_filter_picks_one_network(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    passed(&stop, Network::Sim, "a", 60).await;
    passed(&stop, Network::Metropolitan, "b", 600).await;

    app.get("/delays?route=670&network=metropolitan")
        .await
        .assert_inertia()
        .equals("filters.network", "metropolitan")
        .has_count("summary", 1)
        .equals("summary.0.network", "metropolitan")
        .equals("summary.0.meanMinutes", 10.0)
        .has_count("routes", 2)
        .etc();

    app.get("/delays?route=670")
        .await
        .assert_inertia()
        .equals("filters.network", "sim")
        .has_count("summary", 1)
        .equals("summary.0.network", "sim")
        .etc();
}

#[laravel::test]
async fn a_metropolitan_route_without_manual_passages_shows_no_misleading_numbers(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    create!(Passage::factory() {
        stop: stop,
        network: Network::Metropolitan,
        trip_feed_id: "a",
        route_short_name: "0355",
        operating_on: date(2026, 12, 8),
        scheduled_at: Some(at("10:00:00")),
        status: PassageStatus::NoData,
        passed_at: None::<Timestamp>,
    })
    .await
    .unwrap();

    app.get("/delays")
        .await
        .assert_inertia()
        .has_count("summary", 1)
        .equals("summary.0.network", "metropolitan")
        .equals("summary.0.tripsWithDelay", 0)
        .equals("summary.0.meanMinutes", None::<f64>)
        .equals("summary.0.noData", 1)
        .equals("summary.0.fewData", true)
        .etc();
}

#[laravel::test]
async fn live_reliability_ignores_metropolitan_predictions_and_flags_a_metropolitan_only_analysis(app: Application) {
    let stop = Stop::factory().create().await.unwrap();
    app.travel_to(sao_paulo("2026-12-08T12:00:00"));
    passed(&stop, Network::Sim, "a", 0).await;
    passed(&stop, Network::Metropolitan, "a", 0).await;
    // Same trip id on both networks: only a SIM prediction may count for the SIM passage.
    create!(Prediction::factory() {
        stop: stop,
        network: Network::Metropolitan,
        trip_feed_id: "a",
        operating_on: Some(date(2026, 12, 8)),
        live: true,
        observed_at: at("09:58:00"),
        expected_at: at("10:00:00"),
    })
    .await
    .unwrap();

    app.get("/delays")
        .await
        .assert_inertia()
        .equals("liveReliability.noLiveData", false)
        .equals("liveReliability.bands.1.count", 0)
        .etc();

    app.get("/delays?route=670&network=metropolitan")
        .await
        .assert_inertia()
        .equals("liveReliability.noLiveData", true)
        .etc();
}
