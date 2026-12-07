use app::models::Stop;
use app::seeders;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;

fn fixture(json: &str) -> serde_json::Value {
    serde_json::from_str(json).unwrap()
}

fn departures_920652() -> serde_json::Value {
    fixture(include_str!("fixtures/departures_332_920652.json"))
}

fn sao_paulo(time: &str) -> ZonedDateTime {
    format!("2026-12-07T{time}-03:00[America/Sao_Paulo]").parse().unwrap()
}

#[laravel::test]
async fn the_home_page_lists_the_next_hour_of_arrivals_in_order(app: Application) {
    app.seed(seeders::initial_stop).await;
    let http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .prevent_stray_requests();
    app.travel_to(sao_paulo("09:35:06"));

    app.get("/")
        .await
        .assert_inertia()
        .component("Arrivals/Index")
        .has_count("stops", 1)
        .first("stops", |stop| {
            stop.equals("code", "11172")
                .equals("destination", "TICEN")
                .has_count("arrivals", 3)
                .first("arrivals", |arrival| {
                    arrival
                        .equals("routeShortName", "670")
                        .equals("routeLongName", "Monte Cristo")
                        .equals("minutes", 3)
                        .equals("live", true)
                        .etc()
                })
                .equals("arrivals.1.minutes", 30)
                .equals("arrivals.1.live", true)
                .equals("arrivals.2.minutes", 52)
                .equals("arrivals.2.live", false)
                .etc()
        })
        .has("fetchedAt");

    http.assert_sent(|request| request.url().contains("project_id=332") && request.url().contains("stop_id=920652"));
}

#[laravel::test]
async fn at_least_three_arrivals_are_listed_when_the_next_hour_is_empty(app: Application) {
    app.seed(seeders::initial_stop).await;
    let _http = client::fake().with("mobilibus.com/api/departures*", departures_920652());
    app.travel_to(sao_paulo("13:30:00"));

    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops.0.arrivals", 3)
        .equals("stops.0.arrivals.0.routeShortName", "760")
        .equals("stops.0.arrivals.0.minutes", 174)
        .equals("stops.0.arrivals.1.routeShortName", "672")
        .equals("stops.0.arrivals.1.minutes", 279)
        .equals("stops.0.arrivals.2.routeShortName", "760")
        .equals("stops.0.arrivals.2.live", false);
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
    app.travel_to(sao_paulo("11:30:00"));

    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops.0.arrivals", 1)
        .equals("stops.0.arrivals.0.routeShortName", "670")
        .equals("stops.0.arrivals.0.minutes", 773);

    Ok(())
}

#[laravel::test]
async fn polling_reloads_the_arrivals(app: Application) {
    app.seed(seeders::initial_stop).await;
    let http = client::fake().with("mobilibus.com/api/departures*", departures_920652());
    app.travel_to(sao_paulo("09:35:06"));

    let page = app.get("/").await.assert_inertia();
    app.travel(1.minute());

    page.reload_only(&["stops", "fetchedAt"])
        .await
        .equals("stops.0.arrivals.0.minutes", 2);

    http.assert_sent_count(2);
}
