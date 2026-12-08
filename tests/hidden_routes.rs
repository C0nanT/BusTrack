mod common;

use app::models::{HiddenRoute, Network, Stop};
use app::seeders;
use common::{board, departures_625_28455621, departures_920652, sao_paulo, scheduled};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;
use serde_json::{Value, json};

fn monday(time: &str) -> ZonedDateTime {
    sao_paulo(&format!("2026-12-07T{time}"))
}

#[laravel::test]
async fn hiding_a_line_removes_it_from_that_stop_only(app: Application) -> laravel::Result<()> {
    let stop = create!(Stop::factory() { destination: "TICEN" }).await?;
    create!(Stop::factory() { destination: "TICEN" }).await?;
    let _http = client::fake().with("mobilibus.com/api/departures*", departures_920652());
    app.travel_to(monday("09:35:06"));

    app.post(format!("/stops/{}/hidden-routes", stop.id))
        .from("/")
        .form([("network", "sim"), ("route_short_name", "670")])
        .await
        .assert_redirect();

    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops", 2)
        .has_count("stops.0.arrivals", 3)
        .equals("stops.0.arrivals.0.routeShortName", "760")
        .equals("stops.0.arrivals.1.routeShortName", "760")
        .equals("stops.0.arrivals.2.routeShortName", "672")
        .equals("stops.0.hiddenRoutes.0.routeShortName", "670")
        .equals("stops.0.hiddenRoutes.0.network", "sim")
        .equals("stops.1.arrivals.0.routeShortName", "670")
        .equals("stops.1.arrivals.0.minutes", 3)
        .has_count("stops.1.hiddenRoutes", 0);

    let hidden = HiddenRoute::query().first().await?.unwrap();
    assert_eq!(hidden.network, Network::Sim);

    Ok(())
}

#[laravel::test]
async fn showing_a_hidden_line_brings_it_back(app: Application) -> laravel::Result<()> {
    let stop = create!(Stop::factory() { destination: "TICEN" }).await?;
    let hidden = create!(HiddenRoute {
        stop_id: stop.id,
        route_short_name: "670",
        ..
    })
    .await?;
    let _http = client::fake().with("mobilibus.com/api/departures*", departures_920652());
    app.travel_to(monday("09:35:06"));

    app.delete(format!("/stops/{}/hidden-routes/{}", stop.id, hidden.id))
        .await
        .assert_redirect();

    app.get("/")
        .await
        .assert_inertia()
        .equals("stops.0.arrivals.0.routeShortName", "670")
        .equals("stops.0.arrivals.0.minutes", 3)
        .equals("stops.0.arrivals.0.status", "live")
        .has_count("stops.0.hiddenRoutes", 0);

    Ok(())
}

/// The SIM board of a linked stop, with its 17h00 and 17h30 trips renamed to `route_short_name`.
fn sim_board_of(route_short_name: &str) -> Value {
    let mut sim = board(vec![
        scheduled("3172899S700449P170000", "17:00:00"),
        scheduled("3172899S700449P173000", "17:30:00"),
    ]);
    sim["trips"][0]["shortName"] = json!(route_short_name);
    sim
}

async fn fake_both_networks(
    app: &Application,
    route_short_name: &str,
) -> laravel::Result<laravel::http::client::HttpFake> {
    app.seed(seeders::initial_stop).await;
    app.seed(seeders::metropolitan_link).await;
    Ok(client::fake()
        .with(
            "mobilibus.com/api/departures*project_id=332*",
            sim_board_of(route_short_name),
        )
        .with(
            "mobilibus.com/api/departures*project_id=625*",
            departures_625_28455621(),
        )
        .prevent_stray_requests())
}

#[laravel::test]
async fn hiding_a_metropolitan_line_keeps_the_sim_line_with_the_same_number(app: Application) -> laravel::Result<()> {
    let _http = fake_both_networks(&app, "0362").await?;
    let stop = Stop::query().first().await?.unwrap();
    app.travel_to(sao_paulo("2026-12-08T16:51:00"));

    app.post(format!("/stops/{}/hidden-routes", stop.id))
        .from("/")
        .form([("network", "metropolitan"), ("route_short_name", "0362")])
        .await
        .assert_redirect();

    app.get("/")
        .await
        .assert_inertia()
        .equals("stops.0.hiddenRoutes.0.routeShortName", "0362")
        .equals("stops.0.hiddenRoutes.0.network", "metropolitan")
        .equals("stops.0.arrivals.0.routeShortName", "0355")
        .equals("stops.0.arrivals.1.routeShortName", "0362")
        .equals("stops.0.arrivals.1.network", "sim")
        .equals("stops.0.arrivals.1.minutes", 9);

    Ok(())
}

#[laravel::test]
async fn hiding_a_sim_line_keeps_the_metropolitan_line_with_the_same_number(app: Application) -> laravel::Result<()> {
    let _http = fake_both_networks(&app, "0362").await?;
    let stop = Stop::query().first().await?.unwrap();
    app.travel_to(sao_paulo("2026-12-08T16:51:00"));

    app.post(format!("/stops/{}/hidden-routes", stop.id))
        .from("/")
        .form([("network", "sim"), ("route_short_name", "0362")])
        .await
        .assert_redirect();

    app.get("/")
        .await
        .assert_inertia()
        .equals("stops.0.hiddenRoutes.0.network", "sim")
        .equals("stops.0.arrivals.0.routeShortName", "0355")
        .equals("stops.0.arrivals.1.routeShortName", "0362")
        .equals("stops.0.arrivals.1.network", "metropolitan")
        .equals("stops.0.arrivals.1.minutes", 11);

    Ok(())
}

#[laravel::test]
async fn showing_a_hidden_metropolitan_line_brings_it_back_without_touching_the_sim_line(
    app: Application,
) -> laravel::Result<()> {
    let _http = fake_both_networks(&app, "0362").await?;
    let stop = Stop::query().first().await?.unwrap();
    let hidden = create!(HiddenRoute {
        stop_id: stop.id,
        network: Network::Metropolitan,
        route_short_name: "0362",
        ..
    })
    .await?;
    app.travel_to(sao_paulo("2026-12-08T16:51:00"));

    app.delete(format!("/stops/{}/hidden-routes/{}", stop.id, hidden.id))
        .await
        .assert_redirect();

    app.get("/")
        .await
        .assert_inertia()
        .has_count("stops.0.hiddenRoutes", 0)
        .equals("stops.0.arrivals.1.routeShortName", "0362")
        .equals("stops.0.arrivals.1.network", "sim")
        .equals("stops.0.arrivals.1.minutes", 9)
        .equals("stops.0.arrivals.2.routeShortName", "0362")
        .equals("stops.0.arrivals.2.network", "metropolitan")
        .equals("stops.0.arrivals.2.minutes", 11);

    Ok(())
}
