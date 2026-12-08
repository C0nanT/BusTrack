mod common;

use app::models::Stop;
use common::fixture;
use laravel::http::client::{self, HttpFake};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

/// The captured SIM and metropolitan tiles around stop 11172, and the metropolitan board of stop 237.
fn mobilibus() -> HttpFake {
    client::fake()
        .with(
            "mobilibus.com/api/stops*project_id=332*tile=5981,9499,16",
            fixture(include_str!("fixtures/stops_332_tile_5981_9499_16.json")),
        )
        .with(
            "mobilibus.com/api/stops*project_id=625*tile=5981,9499,16",
            fixture(include_str!("fixtures/stops_625_tile_5981_9499_16.json")),
        )
        .with("mobilibus.com/api/stops*", json!([]))
        .with(
            "mobilibus.com/api/departures*project_id=625*",
            fixture(include_str!("fixtures/departures_625_28455621.json")),
        )
        .with(
            "mobilibus.com/api/departures*project_id=332*",
            fixture(include_str!("fixtures/departures_332_920652.json")),
        )
        .prevent_stray_requests()
}

async fn stop_with_position() -> laravel::Result<Stop> {
    create!(Stop::factory() {
        code: "11172",
        source_stop_id: 920652,
        lat: Some(-27.598409),
        lng: Some(-48.578141),
    })
    .await
}

#[laravel::test]
async fn nearby_metropolitan_stops_are_suggested_nearest_first_including_those_without_a_code(app: Application) {
    let _http = mobilibus();

    app.get("/stops/metropolitan/suggestions?lat=-27.598409&lng=-48.578141")
        .await
        .assert_ok()
        .assert_json_count(6)
        .assert_json_path("0.distance", 4)
        .assert_json_path("5.stopId", 28456900)
        .assert_json_path("5.code", "180")
        .assert_json_path("5.distance", 98)
        .assert_json_path("2.code", serde_json::Value::Null);
}

#[laravel::test]
async fn stops_beyond_the_radius_are_not_suggested(app: Application) {
    let _http = mobilibus();

    // Far from every stop of the captured tile.
    app.get("/stops/metropolitan/suggestions?lat=-27.5900&lng=-48.5700")
        .await
        .assert_ok()
        .assert_json_count(0);
}

#[laravel::test]
async fn positions_outside_the_city_are_not_looked_up(app: Application) {
    let http = mobilibus();

    app.get("/stops/metropolitan/suggestions?lat=-23.55&lng=-46.63")
        .await
        .assert_not_found();
    http.assert_nothing_sent();
}

#[laravel::test]
async fn a_metropolitan_stop_preview_is_reused_for_thirty_seconds(app: Application) {
    let http = mobilibus();
    app.travel_to(laravel::now());

    for _ in 0..2 {
        app.get("/stops/metropolitan/28455621/lines").await.assert_ok();
    }

    http.assert_sent_count(1);
}

#[laravel::test]
async fn a_metropolitan_stop_previews_its_lines(app: Application) {
    let _http = mobilibus();

    app.get("/stops/metropolitan/28455621/lines")
        .await
        .assert_ok()
        .assert_json_count(62)
        .assert_json_path("0.shortName", "0242");
}

#[laravel::test]
async fn a_new_stop_is_registered_with_its_position_and_metropolitan_link(app: Application) {
    let _http = mobilibus();

    app.post("/stops")
        .json(json!({
            "code": "11172",
            "destination": "TICEN",
            "metropolitan_stop_id": 28455621,
            "metropolitan_destination": "Florianópolis",
        }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "stops",
        json!({
            "code": "11172",
            "lat": -27.598409,
            "lng": -48.578141,
            "metropolitan_stop_id": 28455621,
            "metropolitan_code": "237",
            "metropolitan_name": "Avenida Governador Ivo Silveira, 4276-4326",
            "metropolitan_destination": "Florianópolis",
        }),
    )
    .await;
}

#[laravel::test]
async fn editing_links_the_metropolitan_stop_and_unlinking_clears_it(app: Application) -> laravel::Result<()> {
    let _http = mobilibus();
    let stop = stop_with_position().await?;

    app.put(format!("/stops/{}", stop.id))
        .json(json!({
            "destination": "TICEN",
            "metropolitan_stop_id": 28455621,
            "metropolitan_destination": "Florianópolis",
        }))
        .await
        .assert_redirect();
    app.assert_database_has(
        "stops",
        json!({ "id": stop.id, "metropolitan_stop_id": 28455621, "metropolitan_destination": "Florianópolis" }),
    )
    .await;

    app.put(format!("/stops/{}", stop.id))
        .json(json!({ "destination": "TICEN" }))
        .await
        .assert_redirect();
    app.assert_database_has(
        "stops",
        json!({
            "id": stop.id,
            "metropolitan_stop_id": null,
            "metropolitan_code": null,
            "metropolitan_name": null,
            "metropolitan_destination": null,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_old_stop_without_position_can_still_be_edited_and_linked(app: Application) -> laravel::Result<()> {
    let _http = mobilibus();
    let stop = create!(Stop::factory() { code: "11172", source_stop_id: 920652 }).await?;

    app.get(format!("/stops/{}/edit", stop.id))
        .await
        .assert_inertia()
        .component("Stops/Edit")
        .equals("stop.lat", -27.598409);
    assert_eq!(
        Stop::find(stop.id).await?.unwrap().lat,
        None,
        "viewing the form must not write"
    );

    app.put(format!("/stops/{}", stop.id))
        .json(json!({
            "destination": "TICEN",
            "metropolitan_stop_id": 28455621,
            "metropolitan_destination": "Florianópolis",
        }))
        .await
        .assert_redirect();
    app.assert_database_has(
        "stops",
        json!({ "id": stop.id, "lat": -27.598409, "metropolitan_stop_id": 28455621 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_metropolitan_stop_far_from_the_stop_cannot_be_linked(app: Application) -> laravel::Result<()> {
    let _http = mobilibus();
    let stop = stop_with_position().await?;

    app.put(format!("/stops/{}", stop.id))
        .from(&format!("/stops/{}/edit", stop.id))
        .json(json!({
            "destination": "TICEN",
            "metropolitan_stop_id": 28456904,
            "metropolitan_destination": "Florianópolis",
        }))
        .await
        .assert_invalid(&["metropolitan_stop_id"]);

    Ok(())
}

#[laravel::test]
async fn a_linked_stop_needs_a_metropolitan_destination(app: Application) -> laravel::Result<()> {
    let _http = mobilibus();
    let stop = stop_with_position().await?;

    app.put(format!("/stops/{}", stop.id))
        .from(&format!("/stops/{}/edit", stop.id))
        .json(json!({ "destination": "TICEN", "metropolitan_stop_id": 28455621 }))
        .await
        .assert_invalid(&["metropolitan_destination"]);

    Ok(())
}
