mod common;

use app::models::Stop;
use app::seeders;
use common::{board, departures_625_28455621, departures_920652, sao_paulo, scheduled};
use laravel::http::client::{self, HttpFake};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

fn linked_networks() -> HttpFake {
    client::fake()
        .with(
            "mobilibus.com/api/departures*project_id=332*",
            board(vec![scheduled("3172899S700449P170000", "17:00:00")]),
        )
        .with(
            "mobilibus.com/api/departures*project_id=625*",
            departures_625_28455621(),
        )
        .prevent_stray_requests()
}

async fn linked_stop(app: &Application) -> laravel::Result<Stop> {
    app.seed(seeders::initial_stop).await;
    app.seed(seeders::metropolitan_link).await;

    Ok(Stop::query().first().await?.unwrap())
}

#[laravel::test]
async fn a_line_hidden_in_the_browser_leaves_that_stop_only(app: Application) -> laravel::Result<()> {
    let stop = create!(Stop::factory() { destination: "TICEN" }).await?;
    let other = create!(Stop::factory() { destination: "TICEN" }).await?;
    let _http = client::fake().with("mobilibus.com/api/departures*", departures_920652());
    app.travel_to(sao_paulo("2026-12-07T09:35:06"));
    let hidden = format!("{}:sim:670", stop.id);

    app.get("/")
        .cookie("hidden_lines", hidden.clone())
        .await
        .assert_inertia()
        .has_count("stops.0.arrivals", 3)
        .equals("stops.0.arrivals.0.routeShortName", "760")
        .equals("stops.0.arrivals.2.routeShortName", "672")
        .equals("stops.0.hiddenRoutes.0.routeShortName", "670")
        .equals("stops.0.hiddenRoutes.0.network", "sim");

    app.get("/")
        .cookie("hidden_lines", hidden)
        .cookie("selected_stop", other.id.to_string())
        .await
        .assert_inertia()
        .equals("stops.0.arrivals.0.routeShortName", "670")
        .has_count("stops.0.hiddenRoutes", 0);

    Ok(())
}

#[laravel::test]
async fn hiding_a_metropolitan_line_keeps_the_sim_one(app: Application) -> laravel::Result<()> {
    let stop = linked_stop(&app).await?;
    let _http = linked_networks();
    app.travel_to(sao_paulo("2026-12-08T16:51:00"));

    app.get("/")
        .cookie("hidden_lines", format!("{}:metropolitan:0355", stop.id))
        .await
        .assert_inertia()
        .equals("stops.0.arrivals.0.routeShortName", "670")
        .equals("stops.0.hiddenRoutes.0.network", "metropolitan");

    Ok(())
}

#[laravel::test]
async fn hiding_the_metropolitan_network_lists_only_the_sim_buses(app: Application) -> laravel::Result<()> {
    let stop = linked_stop(&app).await?;
    let http = linked_networks();
    app.travel_to(sao_paulo("2026-12-08T16:51:00"));

    app.get("/")
        .cookie("hidden_lines", format!("{}:metropolitan:*", stop.id))
        .await
        .assert_inertia()
        .equals("stops.0.metropolitanHidden", true)
        .has_count("stops.0.arrivals", 1)
        .equals("stops.0.arrivals.0.network", "sim")
        .has_count("stops.0.hiddenRoutes", 0);
    let metropolitan_calls = http
        .sent()
        .iter()
        .filter(|request| request.url().contains("project_id=625"))
        .count();
    assert_eq!(metropolitan_calls, 0);

    Ok(())
}

#[laravel::test]
async fn without_the_cookie_every_line_is_listed(app: Application) -> laravel::Result<()> {
    linked_stop(&app).await?;
    let _http = linked_networks();
    app.travel_to(sao_paulo("2026-12-08T16:51:00"));

    app.get("/")
        .await
        .assert_inertia()
        .equals("stops.0.metropolitanHidden", false)
        .equals("stops.0.arrivals.0.network", "metropolitan")
        .has_count("stops.0.hiddenRoutes", 0);

    Ok(())
}

#[laravel::test]
async fn a_tampered_cookie_is_ignored(app: Application) -> laravel::Result<()> {
    let stop = create!(Stop::factory() { destination: "TICEN" }).await?;
    let _http = client::fake().with("mobilibus.com/api/departures*", departures_920652());
    app.travel_to(sao_paulo("2026-12-07T09:35:06"));

    app.get("/")
        .cookie(
            "hidden_lines",
            format!("junk,{}:bus:670,x:sim:670,{}:sim:", stop.id, stop.id),
        )
        .await
        .assert_inertia()
        .equals("stops.0.arrivals.0.routeShortName", "670")
        .has_count("stops.0.hiddenRoutes", 0);

    Ok(())
}

#[laravel::test]
async fn a_stop_without_a_metropolitan_link_offers_no_toggle(app: Application) {
    app.seed(seeders::initial_stop).await;
    let _http = client::fake().with("mobilibus.com/api/departures*", board(vec![]));

    app.get("/")
        .await
        .assert_inertia()
        .equals("stops.0.metropolitanHidden", Value::Null);
}
