mod common;

use app::models::{FailureReason, Outcome, SourceRequest, Stop, Trigger};
use app::seeders;
use common::{departures_920652, departures_calls, fake_source, fixture, sao_paulo};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;

fn monday(time: &str) -> ZonedDateTime {
    sao_paulo(&format!("2026-12-07T{time}"))
}

#[laravel::test]
async fn the_home_page_lists_the_next_hour_of_arrivals_in_order(app: Application) {
    app.seed(seeders::initial_stop).await;
    let http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .prevent_stray_requests();
    app.travel_to(monday("09:35:06"));

    app.get("/")
        .await
        .assert_inertia()
        .component("Arrivals/Index")
        .has_count("stops", 1)
        .first("stops", |stop| {
            stop.equals("code", "11172")
                .equals("destinations", json!(["TICEN"]))
                .has_count("arrivals", 3)
                .first("arrivals", |arrival| {
                    arrival
                        .equals("routeShortName", "670")
                        .equals("routeLongName", "Monte Cristo")
                        .equals("minutes", 3)
                        .equals("status", "live")
                        .etc()
                })
                .equals("arrivals.1.minutes", 30)
                .equals("arrivals.1.status", "assigned")
                .equals("arrivals.2.minutes", 52)
                .equals("arrivals.2.status", "scheduled")
                .etc()
        })
        .has("stops.0.updatedAt");

    http.assert_sent(|request| request.url().contains("project_id=332") && request.url().contains("stop_id=920652"));
}

#[laravel::test]
async fn at_least_three_arrivals_are_listed_when_the_next_hour_is_empty(app: Application) {
    app.seed(seeders::initial_stop).await;
    let _http = fake_source();
    app.travel_to(monday("13:30:00"));

    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops.0.arrivals", 3)
        .equals("stops.0.arrivals.0.routeShortName", "760")
        .equals("stops.0.arrivals.0.minutes", 174)
        .equals("stops.0.arrivals.1.routeShortName", "672")
        .equals("stops.0.arrivals.1.minutes", 279)
        .equals("stops.0.arrivals.2.routeShortName", "760")
        .equals("stops.0.arrivals.2.status", "scheduled");
}

#[laravel::test]
async fn only_trips_heading_to_the_stop_destination_are_listed(app: Application) -> laravel::Result<()> {
    create!(Stop::factory() {
        source_stop_id: 920649,
        destination: "MONTE CRÍSTO",
    })
    .await?;
    let _http = client::fake().with(
        "mobilibus.com/api/departures*",
        fixture(include_str!("fixtures/departures_332_920649.json")),
    );
    app.travel_to(monday("11:30:00"));

    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops.0.arrivals", 1)
        .equals("stops.0.arrivals.0.routeShortName", "670")
        .equals("stops.0.arrivals.0.minutes", 773);

    Ok(())
}

#[laravel::test]
async fn the_picker_offers_every_stop_and_the_first_one_is_shown(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("mobilibus.com/api/departures*stop_id=920652*", departures_920652())
        .prevent_stray_requests();
    let first = create!(Stop::factory() { source_stop_id: 920652, code: "11172", destination: "TICEN" }).await?;
    create!(Stop::factory() { source_stop_id: 920737, code: "11242", destination: "TICEN" }).await?;

    app.get("/")
        .await
        .assert_inertia()
        .has_count("choices", 2)
        .equals("choices.1.code", "11242")
        .has_count("stops", 1)
        .equals("stops.0.id", first.id);

    Ok(())
}

#[laravel::test]
async fn the_cookie_picks_the_only_stop_whose_buses_are_fetched(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("mobilibus.com/api/departures*", departures_920652());
    create!(Stop::factory() { source_stop_id: 920652, destination: "TICEN" }).await?;
    let picked = create!(Stop::factory() { source_stop_id: 920737, code: "11242", destination: "TICEN" }).await?;

    app.get("/")
        .cookie("selected_stop", picked.id.to_string())
        .await
        .assert_inertia()
        .has_count("stops", 1)
        .equals("stops.0.code", "11242");

    let sent = http.sent();
    assert_eq!(departures_calls(&http), 1);
    assert!(sent.iter().all(|request| !request.url().contains("stop_id=920652")));

    Ok(())
}

#[laravel::test]
async fn a_cookie_naming_no_stop_shows_the_first_one(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("mobilibus.com/api/departures*", departures_920652());
    let first = create!(Stop::factory() { source_stop_id: 920652, destination: "TICEN" }).await?;
    create!(Stop::factory() { source_stop_id: 920737, destination: "TICEN" }).await?;

    for cookie in ["999999", "abc"] {
        app.get("/")
            .cookie("selected_stop", cookie)
            .await
            .assert_inertia()
            .has_count("stops", 1)
            .equals("stops.0.id", first.id);
    }

    Ok(())
}

#[laravel::test]
async fn the_monte_cristo_stop_lists_only_buses_to_its_destinations(app: Application) {
    app.seed(seeders::monte_cristo_stop).await;
    let _http = client::fake().with(
        "mobilibus.com/api/departures*",
        fixture(include_str!("fixtures/departures_332_920651.json")),
    );
    // The 760 to Morro do Geraldo comes at 11:07, but the list starts with the 672 via Edith Gama Ramos.
    app.travel_to(sao_paulo("2026-12-10T11:00:00"));

    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops", 1)
        .equals("stops.0.code", "11161")
        .equals(
            "stops.0.destinations",
            json!(["Monte Cristo", "Monte Cristo via Esc. Edith Gama Ramos"]),
        )
        .has_count("stops.0.arrivals", 3)
        .equals("stops.0.arrivals.0.routeShortName", "672")
        .equals("stops.0.arrivals.0.minutes", 52)
        .equals("stops.0.arrivals.1.routeShortName", "672")
        .equals("stops.0.arrivals.2.routeShortName", "672");
}

#[laravel::test]
async fn polling_reloads_the_arrivals(app: Application) {
    app.seed(seeders::initial_stop).await;
    let http = fake_source();
    app.travel_to(monday("09:35:06"));

    let page = app.get("/").await.assert_inertia();
    app.travel(1.minute());

    page.reload_only(&["stops"])
        .await
        .equals("stops.0.arrivals.0.minutes", 2);

    assert_eq!(departures_calls(&http), 2);
}

#[laravel::test]
async fn every_source_call_is_recorded(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let _http = fake_source();
    app.travel_to(monday("09:35:06"));

    app.get("/").await.assert_ok();

    let requests = SourceRequest::query()
        .filter(SourceRequest::endpoint.like("%/departures%"))
        .get()
        .await?;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].outcome, Outcome::Success);
    assert_eq!(requests[0].trigger, Trigger::Adhoc);
    assert!(requests[0].trips_count.unwrap() > 0);
    assert!(requests[0].endpoint.contains("mobilibus.com/api/departures"));
    assert_eq!(requests[0].failure_reason, None);

    Ok(())
}

#[laravel::test]
async fn opening_the_page_twice_within_thirty_seconds_calls_the_source_once(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let http = fake_source();
    app.travel_to(monday("09:35:06"));

    app.get("/").await.assert_ok();
    app.travel(20.seconds());
    app.get("/")
        .await
        .assert_inertia()
        .equals("stops.0.arrivals.0.minutes", 3);

    assert_eq!(departures_calls(&http), 1);
    assert_eq!(
        SourceRequest::query()
            .filter(SourceRequest::endpoint.like("%/departures%"))
            .count()
            .await?,
        1
    );

    app.travel(11.seconds());
    app.get("/").await.assert_ok();
    assert_eq!(departures_calls(&http), 2);

    Ok(())
}

#[laravel::test]
async fn a_failed_call_shows_the_banner_with_the_last_successful_time(app: Application) {
    app.seed(seeders::initial_stop).await;
    let _http = client::fake()
        .with(
            "mobilibus.com/api/departures*",
            client::sequence()
                .push(departures_920652())
                .push(client::response().status(503)),
        )
        .prevent_stray_requests();
    app.travel_to(monday("09:35:06"));
    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops.0.sourceFailures", 0);

    app.travel(1.minute());
    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops.0.arrivals", 0)
        .equals("stops.0.sourceFailures.0.lastSuccessAt", "09:35");
}

#[laravel::test]
async fn failures_are_recorded_with_their_reason(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let http = client::fake()
        .with(
            "mobilibus.com/api/departures*",
            client::sequence()
                .push(client::response().status(503))
                .push(json!({ "unexpected": true }))
                .push(client::failed_connection()),
        )
        .prevent_stray_requests();

    for _ in 0..3 {
        app.get("/").await.assert_ok();
    }

    http.assert_sent_count(3);
    let requests = SourceRequest::query().order_by(SourceRequest::id.asc()).get().await?;
    let reasons: Vec<_> = requests.iter().map(|request| request.failure_reason).collect();
    assert_eq!(
        reasons,
        [
            Some(FailureReason::Http),
            Some(FailureReason::UnexpectedFormat),
            Some(FailureReason::Connection)
        ]
    );
    assert_eq!(requests[0].http_status, Some(503));
    assert!(
        requests
            .iter()
            .all(|request| request.outcome == Outcome::Failure && request.trips_count.is_none())
    );

    Ok(())
}

#[laravel::test]
async fn the_update_time_is_the_last_successful_query_not_the_page_load(app: Application) {
    app.seed(seeders::initial_stop).await;
    let _http = client::fake().with(
        "mobilibus.com/api/departures*",
        client::sequence()
            .push(departures_920652())
            .push(client::response().status(503)),
    );
    let queried_at = serde_json::to_value(monday("09:35:06").timestamp()).unwrap();
    app.travel_to(monday("09:35:06"));
    app.get("/").await.assert_ok();

    app.travel(20.seconds());
    app.get("/")
        .await
        .assert_inertia()
        .equals("stops.0.updatedAt", queried_at.clone())
        .etc();

    app.travel(40.seconds());
    app.get("/")
        .await
        .assert_inertia()
        .equals("stops.0.updatedAt", queried_at)
        .etc();
}

#[laravel::test]
async fn asking_for_fresh_data_reuses_an_answer_for_only_fifteen_seconds(app: Application) {
    app.seed(seeders::initial_stop).await;
    let http = fake_source();
    app.travel_to(monday("09:35:06"));
    let trip_details_calls = || {
        http.sent()
            .iter()
            .filter(|request| request.url().contains("mobilibus.com/api/trip-details"))
            .count()
    };

    app.get("/").await.assert_ok();
    app.travel(14.seconds());
    app.get("/").header("x-fresh", "1").await.assert_inertia().has("map");
    assert_eq!((departures_calls(&http), trip_details_calls()), (1, 1));

    app.travel(2.seconds());
    app.get("/").await.assert_inertia().has("map");
    assert_eq!((departures_calls(&http), trip_details_calls()), (1, 1));

    app.get("/").header("x-fresh", "1").await.assert_inertia().has("map");
    assert_eq!((departures_calls(&http), trip_details_calls()), (2, 2));
}
