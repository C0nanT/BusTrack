mod common;

use app::models::Stop;
use common::{board, sao_paulo, scheduled, trip_details_3172899};
use laravel::http::client::{self, HttpFake};
use laravel::model::create;
use laravel::testing::prelude::*;

/// A board of the Ivo Silveira stop and one of the Santos Saraiva stop, each departure its own trip.
fn boards(ivo: &[&str], santos: &[&str]) -> HttpFake {
    let departures = |prefix: &str, times: &[&str]| {
        times
            .iter()
            .enumerate()
            .map(|(index, time)| scheduled(&format!("{prefix}{index}"), time))
            .collect()
    };

    client::fake()
        .with(
            "mobilibus.com/api/departures*stop_id=920652*",
            board(departures("ivo", ivo)),
        )
        .with(
            "mobilibus.com/api/departures*stop_id=920737*",
            board(departures("santos", santos)),
        )
        .with("mobilibus.com/api/trip-details*", trip_details_3172899())
        .prevent_stray_requests()
}

async fn ticen_stops() -> laravel::Result<(Stop, Stop)> {
    let ivo = create!(Stop::factory() {
        source_stop_id: 920652,
        code: "11172",
        destination: "TICEN",
        lat: Some(-27.598409),
        lng: Some(-48.578141),
    })
    .await?;
    let santos = create!(Stop::factory() {
        source_stop_id: 920737,
        destination: "TICEN",
        lat: Some(-27.596077),
        lng: Some(-48.582953),
    })
    .await?;
    create!(Stop::factory() { source_stop_id: 920651, destination: "Monte Cristo" }).await?;

    Ok((ivo, santos))
}

#[laravel::test]
async fn the_buses_of_both_ticen_stops_share_one_list_soonest_first(app: Application) -> laravel::Result<()> {
    let (ivo, santos) = ticen_stops().await?;
    let _http = boards(&["10:20:00", "10:40:00"], &["10:08:00", "10:30:00"]);
    app.travel_to(sao_paulo("2026-12-10T10:00:00"));

    app.get("/ticen")
        .await
        .assert_inertia()
        .component("Ticen/Index")
        .has_count("failures", 0)
        .has_count("arrivals", 4)
        .equals("arrivals.0.stopId", santos.id)
        .equals("arrivals.0.minutes", 8)
        .equals("arrivals.1.stopId", ivo.id)
        .equals("arrivals.1.stopName", ivo.name.clone())
        .equals("arrivals.2.stopId", santos.id)
        .equals("arrivals.3.stopId", ivo.id);

    Ok(())
}

#[laravel::test]
async fn the_list_keeps_only_the_five_soonest_buses(app: Application) -> laravel::Result<()> {
    ticen_stops().await?;
    let _http = boards(
        &["10:05:00", "10:15:00", "10:25:00", "10:35:00"],
        &["10:10:00", "10:20:00", "10:30:00"],
    );
    app.travel_to(sao_paulo("2026-12-10T10:00:00"));

    app.get("/ticen")
        .await
        .assert_inertia()
        .has_count("arrivals", 5)
        .equals("arrivals.4.minutes", 25);

    Ok(())
}

#[laravel::test]
async fn the_map_marks_every_ticen_stop(app: Application) -> laravel::Result<()> {
    ticen_stops().await?;
    let _http = boards(&["10:20:00"], &["10:08:00"]);
    app.travel_to(sao_paulo("2026-12-10T10:00:00"));

    app.get("/ticen")
        .await
        .assert_inertia()
        .has_count("map.stops", 2)
        .equals("map.stops.1.lat", -27.596077);

    Ok(())
}

#[laravel::test]
async fn the_ivo_silveira_stop_wins_a_tie(app: Application) -> laravel::Result<()> {
    let (ivo, _) = ticen_stops().await?;
    let _http = boards(&["10:10:00"], &["10:10:00"]);
    app.travel_to(sao_paulo("2026-12-10T10:00:00"));

    app.get("/ticen")
        .await
        .assert_inertia()
        .equals("arrivals.0.stopId", ivo.id);

    Ok(())
}

#[laravel::test]
async fn the_ivo_silveira_stop_stays_first_with_a_bus_one_minute_later(app: Application) -> laravel::Result<()> {
    let (ivo, _) = ticen_stops().await?;
    let _http = boards(&["10:11:00"], &["10:10:00"]);
    app.travel_to(sao_paulo("2026-12-10T10:00:00"));

    app.get("/ticen")
        .await
        .assert_inertia()
        .equals("arrivals.0.stopId", ivo.id)
        .equals("arrivals.0.minutes", 11)
        .equals("arrivals.1.minutes", 10);

    Ok(())
}

#[laravel::test]
async fn a_bus_two_minutes_sooner_at_santos_saraiva_comes_first(app: Application) -> laravel::Result<()> {
    let (_, santos) = ticen_stops().await?;
    let _http = boards(&["10:12:00"], &["10:10:00"]);
    app.travel_to(sao_paulo("2026-12-10T10:00:00"));

    app.get("/ticen")
        .await
        .assert_inertia()
        .equals("arrivals.0.stopId", santos.id);

    Ok(())
}
