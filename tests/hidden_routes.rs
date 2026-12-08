mod common;

use app::models::{HiddenRoute, Network, Stop};
use common::{departures_920652, sao_paulo};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;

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
        .form([("route_short_name", "670")])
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
