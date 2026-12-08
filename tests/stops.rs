mod common;

use app::models::{FailureReason, Outcome, SourceRequest, Stop, Trigger};
use common::fixture;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

fn mobilibus() -> client::HttpFake {
    client::fake()
        .with(
            "mobilibus.com/api/stops*tile=5981,9499,16",
            fixture(include_str!("fixtures/stops_332_tile_5981_9499_16.json")),
        )
        .with("mobilibus.com/api/stops*", json!([]))
        .with(
            "mobilibus.com/api/departures*",
            fixture(include_str!("fixtures/departures_332_920652.json")),
        )
        .prevent_stray_requests()
}

#[laravel::test]
async fn the_stops_page_lists_registered_stops(app: Application) -> laravel::Result<()> {
    create!(Stop::factory() { code: "11172", destination: "TICEN" }).await?;
    create!(Stop::factory() { code: "11163", destination: "Monte Cristo" }).await?;

    app.get("/stops")
        .await
        .assert_inertia()
        .component("Stops/Index")
        .has_count("stops", 2)
        .equals("stops.0.code", "11172")
        .equals("stops.0.collectingUntil", serde_json::Value::Null)
        .equals("stops.1.destination", "Monte Cristo");

    Ok(())
}

#[laravel::test]
async fn looking_up_a_code_previews_the_stop_and_its_lines(app: Application) {
    let http = mobilibus();

    app.get("/stops/create?code=11172")
        .await
        .assert_inertia()
        .component("Stops/Create")
        .equals("notFound", false)
        .equals("stop.stopId", 920652)
        .equals("stop.name", "Avenida Governador Ivo Silveira")
        .equals("stop.address", "Avenida Governador Ivo Silveira 1073")
        .has_count("lines", 4)
        .equals("lines.0.shortName", "604")
        .equals("lines.0.headsign", "TICEN");

    http.assert_sent(|request| request.url().contains("tile=5981,9499"));
    http.assert_sent(|request| request.url().contains("stop_id=920652"));
}

#[laravel::test]
async fn looking_up_an_unknown_code_says_it_was_not_found(app: Application) {
    let _http = mobilibus();

    app.get("/stops/create?code=00000")
        .await
        .assert_inertia()
        .component("Stops/Create")
        .equals("notFound", true)
        .missing("stop");
}

#[laravel::test]
async fn a_stop_is_registered_from_its_code(app: Application) {
    let _http = mobilibus();

    app.post("/stops")
        .json(json!({
            "code": "11172",
            "destination": "TICEN",
        }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "stops",
        json!({ "code": "11172", "source_stop_id": 920652, "name": "Avenida Governador Ivo Silveira", "destination": "TICEN" }),
    )
    .await;
}

#[laravel::test]
async fn an_unknown_code_is_a_validation_error(app: Application) {
    let _http = mobilibus();

    app.post("/stops")
        .from("/stops/create")
        .json(json!({
            "code": "00000",
            "destination": "TICEN",
        }))
        .await
        .assert_invalid_messages(&[("code", "não encontrado")]);

    app.assert_database_empty("stops").await;
}

#[laravel::test]
async fn the_same_stop_cannot_be_registered_twice(app: Application) -> laravel::Result<()> {
    let _http = mobilibus();
    create!(Stop::factory() { source_stop_id: 920652, code: "11172" }).await?;

    app.post("/stops")
        .from("/stops/create")
        .json(json!({
            "code": "11172",
            "destination": "TICEN",
        }))
        .await
        .assert_invalid(&["code"]);

    app.assert_database_count("stops", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_form_needs_a_destination(app: Application) {
    let _http = mobilibus();

    app.post("/stops")
        .from("/stops/create")
        .json(json!({
            "code": "11172",
        }))
        .await
        .assert_invalid(&["destination"]);

    app.assert_database_empty("stops").await;
}

#[laravel::test]
async fn the_edit_page_shows_the_stop(app: Application) -> laravel::Result<()> {
    let stop = create!(Stop::factory() { destination: "TICEN" }).await?;

    app.get(format!("/stops/{}/edit", stop.id))
        .await
        .assert_inertia()
        .component("Stops/Edit")
        .equals("stop.destination", "TICEN");

    Ok(())
}

#[laravel::test]
async fn a_stop_destination_can_be_edited(app: Application) -> laravel::Result<()> {
    let _http = mobilibus();
    let stop = create!(Stop::factory() { code: "11172", destination: "TICEN" }).await?;

    app.put(format!("/stops/{}", stop.id))
        .json(json!({
            "destination": "Monte Cristo",
        }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "stops",
        json!({ "id": stop.id, "code": "11172", "destination": "Monte Cristo" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_stop_can_be_deleted(app: Application) -> laravel::Result<()> {
    let _http = mobilibus();
    let stop = Stop::factory().create().await?;
    create!(SourceRequest::factory() { stop: &stop }).await?;

    app.delete(format!("/stops/{}", stop.id)).await.assert_redirect();

    app.assert_model_missing(&stop).await;
    app.assert_database_empty("source_requests").await;

    Ok(())
}

#[laravel::test]
async fn the_home_page_shows_every_registered_stop(app: Application) -> laravel::Result<()> {
    let _http = mobilibus();
    create!(Stop::factory() { source_stop_id: 920652, destination: "TICEN" }).await?;
    create!(Stop::factory() { source_stop_id: 920649, destination: "TICEN" }).await?;

    app.get("/").await.assert_inertia().has_count("stops", 2);

    Ok(())
}

#[laravel::test]
async fn every_call_made_by_the_lookup_is_recorded(app: Application) -> laravel::Result<()> {
    let _http = mobilibus();

    app.get("/stops/create?code=11172").await.assert_ok();

    let requests = SourceRequest::query().order_by(SourceRequest::id.asc()).get().await?;
    // 15 map tiles are scanned before the stop shows up, then its departures are previewed.
    assert_eq!(requests.len(), 16);
    assert!(requests.iter().all(|request| request.stop_id.is_none()
        && request.trigger == Trigger::Adhoc
        && request.outcome == Outcome::Success));
    assert!(
        requests[..15]
            .iter()
            .all(|request| request.endpoint.contains("/api/stops"))
    );
    assert!(requests[15].endpoint.contains("/api/departures"));
    assert_eq!(requests[15].trips_count, Some(24));

    Ok(())
}

#[laravel::test]
async fn a_source_failure_during_lookup_is_shown_and_recorded(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("mobilibus.com/api/stops*", client::response().status(503))
        .prevent_stray_requests();

    app.get("/stops/create?code=11172")
        .await
        .assert_inertia()
        .component("Stops/Create")
        .equals("sourceUnavailable", true)
        .equals("notFound", false)
        .missing("stop")
        .etc();

    let request = SourceRequest::query().first().await?.unwrap();
    assert_eq!(request.outcome, Outcome::Failure);
    assert_eq!(request.failure_reason, Some(FailureReason::Http));
    assert_eq!(request.http_status, Some(503));

    Ok(())
}

#[laravel::test]
async fn a_source_failure_during_preview_still_shows_the_stop(app: Application) {
    let _http = client::fake()
        .with(
            "mobilibus.com/api/stops*tile=5981,9499,16",
            fixture(include_str!("fixtures/stops_332_tile_5981_9499_16.json")),
        )
        .with("mobilibus.com/api/stops*", json!([]))
        .with("mobilibus.com/api/departures*", client::failed_connection())
        .prevent_stray_requests();

    app.get("/stops/create?code=11172")
        .await
        .assert_inertia()
        .equals("sourceUnavailable", true)
        .equals("stop.stopId", 920652)
        .has_count("lines", 0)
        .etc();
}

#[laravel::test]
async fn a_source_failure_while_saving_is_a_clear_error(app: Application) {
    let _http = client::fake()
        .with("mobilibus.com/api/stops*", client::response().status(503))
        .prevent_stray_requests();

    app.post("/stops")
        .from("/stops/create")
        .json(json!({
            "code": "11172",
            "destination": "TICEN",
        }))
        .await
        .assert_invalid_messages(&[("code", "não respondeu")]);

    app.assert_database_empty("stops").await;
}

#[laravel::test]
async fn a_map_tile_lists_its_stops_for_picking(app: Application) {
    let http = mobilibus();

    app.get("/stops/tiles/5981/9499")
        .await
        .assert_ok()
        .assert_json_path("0.code", "11097")
        .assert_json_path("0.name", "Avenida Almirante Tamandaré, 106-338");

    app.get("/stops/tiles/5981/9499").await.assert_ok();

    // The second view of the tile comes from the cache.
    assert_eq!(http.sent().len(), 1);
}

#[laravel::test]
async fn a_tile_outside_florianopolis_is_not_found(app: Application) {
    let _http = mobilibus();

    app.get("/stops/tiles/1/1").await.assert_not_found();
}

#[laravel::test]
async fn a_source_failure_on_a_tile_is_unavailable(app: Application) {
    let _http = client::fake()
        .with("mobilibus.com/api/stops*", client::response().status(503))
        .prevent_stray_requests();

    app.get("/stops/tiles/5981/9499").await.assert_status(503);
}

#[laravel::test]
async fn a_stop_picked_on_the_map_is_looked_up_on_its_tile_first(app: Application) {
    let http = mobilibus();

    app.get("/stops/create?code=11172&column=5981&row=9499")
        .await
        .assert_inertia()
        .equals("stop.stopId", 920652)
        .etc();

    let tile_calls = http
        .sent()
        .iter()
        .filter(|request| request.url().contains("/api/stops"))
        .count();
    assert_eq!(tile_calls, 1);
}

#[laravel::test]
async fn a_stop_picked_on_the_map_is_registered_from_its_tile(app: Application) {
    let http = mobilibus();

    app.post("/stops")
        .json(json!({ "code": "11172", "destination": "TICEN", "column": 5981, "row": 9499 }))
        .await
        .assert_redirect();

    app.assert_database_has("stops", json!({ "source_stop_id": 920652 }))
        .await;
    let tile_calls = http
        .sent()
        .iter()
        .filter(|request| request.url().contains("/api/stops"))
        .count();
    assert_eq!(tile_calls, 1);
}
