mod common;

use app::console::collect_departures;
use app::models::{Network, Outcome, Prediction, SourceRequest, Stop};
use app::seeders;
use common::{board, departures_625_28455621, departures_calls, sao_paulo, scheduled};
use laravel::http::client::{self, HttpFake};
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;
use serde_json::{Value, json};

/// The captured metropolitan board has 145 departures, 42 of them today to Florianópolis, 11 within the hour of 16h51.
fn tuesday(time: &str) -> ZonedDateTime {
    sao_paulo(&format!("2026-12-08T{time}"))
}

/// A SIM board with two scheduled 670 trips, at 17h00 and 17h30.
fn sim_board() -> Value {
    board(vec![
        scheduled("3172899S700449P170000", "17:00:00"),
        scheduled("3172899S700449P173000", "17:30:00"),
    ])
}

/// Each network answers with its board, or with a 503 when `None`.
fn fake_networks(sim: Option<Value>, metropolitan: Option<Value>) -> HttpFake {
    let answer = |board: Option<Value>| match board {
        Some(board) => client::response().json(board),
        None => client::response().status(503),
    };
    client::fake()
        .with("mobilibus.com/api/departures*project_id=332*", answer(sim))
        .with("mobilibus.com/api/departures*project_id=625*", answer(metropolitan))
        .prevent_stray_requests()
}

async fn seed_linked_stop(app: &Application) {
    app.seed(seeders::initial_stop).await;
    app.seed(seeders::metropolitan_link).await;
}

#[laravel::test]
async fn a_linked_stop_lists_sim_and_metropolitan_buses_together_in_arrival_order(app: Application) {
    seed_linked_stop(&app).await;
    let _http = fake_networks(Some(sim_board()), Some(departures_625_28455621()));
    app.travel_to(tuesday("16:51:00"));

    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops", 1)
        .has_count("stops.0.arrivals", 13)
        .equals("stops.0.arrivals.0.routeShortName", "0355")
        .equals("stops.0.arrivals.0.network", "metropolitan")
        .equals("stops.0.arrivals.0.status", "scheduled")
        .equals("stops.0.arrivals.0.minutes", 7)
        .equals("stops.0.arrivals.1.routeShortName", "670")
        .equals("stops.0.arrivals.1.network", "sim")
        .equals("stops.0.arrivals.1.minutes", 9)
        .equals("stops.0.arrivals.2.routeShortName", "0362")
        .equals("stops.0.arrivals.2.minutes", 11)
        .has_count("stops.0.sourceFailures", 0);
}

#[laravel::test]
async fn the_metropolitan_destination_matches_by_containing_it_while_the_sim_needs_the_exact_one(
    app: Application,
) -> laravel::Result<()> {
    seed_linked_stop(&app).await;
    let mut stop = Stop::query().first().await?.unwrap();
    update!(stop {
        metropolitan_destination: Some("BARRA DO ARIRIU".to_owned())
    })
    .await?;
    let mut sim = sim_board();
    sim["trips"][0]["headsign"] = json!("TICEN VIA CENTRO");
    let _http = fake_networks(Some(sim), Some(departures_625_28455621()));
    app.travel_to(tuesday("16:51:00"));

    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops.0.arrivals", 3)
        .equals("stops.0.arrivals.0.routeShortName", "0362")
        .equals("stops.0.arrivals.0.minutes", 11)
        .equals("stops.0.arrivals.1.routeShortName", "0362")
        .equals("stops.0.arrivals.1.minutes", 51)
        .equals("stops.0.arrivals.2.network", "metropolitan");

    Ok(())
}

#[laravel::test]
async fn a_metropolitan_failure_keeps_the_sim_buses_and_names_the_network(app: Application) {
    seed_linked_stop(&app).await;
    let _http = fake_networks(Some(sim_board()), None);
    app.travel_to(tuesday("16:51:00"));

    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops.0.arrivals", 2)
        .equals("stops.0.arrivals.0.network", "sim")
        .has_count("stops.0.sourceFailures", 1)
        .equals("stops.0.sourceFailures.0.network", "metropolitan")
        .equals("stops.0.sourceFailures.0.lastSuccessAt", Value::Null);
}

#[laravel::test]
async fn a_sim_failure_keeps_the_metropolitan_buses_and_names_the_network(app: Application) {
    seed_linked_stop(&app).await;
    let _http = fake_networks(None, Some(departures_625_28455621()));
    app.travel_to(tuesday("16:51:00"));

    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops.0.arrivals", 11)
        .equals("stops.0.arrivals.0.network", "metropolitan")
        .has_count("stops.0.sourceFailures", 1)
        .equals("stops.0.sourceFailures.0.network", "sim");
}

#[laravel::test]
async fn each_network_reuses_its_answer_for_thirty_seconds_on_its_own(app: Application) -> laravel::Result<()> {
    seed_linked_stop(&app).await;
    let http = fake_networks(Some(sim_board()), Some(departures_625_28455621()));
    app.travel_to(tuesday("16:51:00"));

    app.get("/").await.assert_ok();
    assert_eq!(departures_calls(&http), 2);

    app.travel(20.seconds());
    app.get("/").await.assert_ok();
    assert_eq!(departures_calls(&http), 2);

    app.travel(11.seconds());
    app.get("/").await.assert_ok();
    assert_eq!(departures_calls(&http), 4);

    let metropolitan = SourceRequest::query()
        .filter(SourceRequest::network.eq(Network::Metropolitan))
        .count()
        .await?;
    assert_eq!(metropolitan, 2);

    Ok(())
}

#[laravel::test]
async fn a_stop_without_a_link_only_queries_the_sim(app: Application) {
    app.seed(seeders::initial_stop).await;
    let http = client::fake()
        .with("mobilibus.com/api/departures*project_id=332*", sim_board())
        .prevent_stray_requests();
    app.travel_to(tuesday("16:51:00"));

    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops.0.arrivals", 2)
        .has_count("stops.0.sourceFailures", 0);

    http.assert_sent_count(1);
}

#[laravel::test]
async fn collection_queries_both_networks_and_records_the_metropolitan_predictions(
    app: Application,
) -> laravel::Result<()> {
    seed_linked_stop(&app).await;
    let http = fake_networks(Some(sim_board()), Some(departures_625_28455621()));
    app.travel_to(tuesday("16:51:00"));
    Stop::keep_collecting(laravel::now().timestamp()).await?;

    collect_departures().await?;

    http.assert_sent_count(2);
    let requests = SourceRequest::query().get().await?;
    assert_eq!(requests.len(), 2);
    assert!(requests.iter().all(|request| request.outcome == Outcome::Success));
    let metropolitan = Prediction::query()
        .filter(Prediction::network.eq(Network::Metropolitan))
        .count()
        .await?;
    assert_eq!(metropolitan, 145);

    Ok(())
}

#[laravel::test]
async fn collection_keeps_the_other_network_when_one_fails(app: Application) -> laravel::Result<()> {
    seed_linked_stop(&app).await;
    let _http = fake_networks(None, Some(departures_625_28455621()));
    app.travel_to(tuesday("16:51:00"));
    Stop::keep_collecting(laravel::now().timestamp()).await?;

    collect_departures().await?;

    let failed = SourceRequest::query()
        .filter(SourceRequest::outcome.eq(Outcome::Failure))
        .get()
        .await?;
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].network, Network::Sim);
    assert_eq!(Prediction::query().count().await?, 145);

    Ok(())
}
