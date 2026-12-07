use app::models::Stop;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

fn fixture(json: &str) -> serde_json::Value {
    serde_json::from_str(json).unwrap()
}

fn mobilibus() -> client::HttpFake {
    client::fake()
        .with(
            "mobilibus.com/api/stops*tile=5981%2C9499%2C16",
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
        .equals("stops.0.collectionStartsAt", "11:00")
        .equals("stops.0.collectionEndsAt", "12:00")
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

    http.assert_sent(|request| request.url().contains("tile=5981%2C9499"));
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
            "collection_weekdays": [1, 2, 3],
            "collection_starts_at": "11:00",
            "collection_ends_at": "12:30",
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
            "collection_weekdays": [1],
            "collection_starts_at": "11:00",
            "collection_ends_at": "12:00",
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
            "collection_weekdays": [1],
            "collection_starts_at": "11:00",
            "collection_ends_at": "12:00",
        }))
        .await
        .assert_invalid(&["code"]);

    app.assert_database_count("stops", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_form_needs_a_destination_a_day_and_a_window_that_ends_after_it_starts(app: Application) {
    let _http = mobilibus();

    app.post("/stops")
        .from("/stops/create")
        .json(json!({
            "code": "11172",
            "collection_weekdays": [],
            "collection_starts_at": "12:00",
            "collection_ends_at": "11:00",
        }))
        .await
        .assert_invalid(&["destination", "collection_weekdays", "collection_ends_at"]);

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
async fn a_stop_destination_and_window_can_be_edited(app: Application) -> laravel::Result<()> {
    let _http = mobilibus();
    let stop = create!(Stop::factory() { code: "11172", destination: "TICEN" }).await?;

    app.put(format!("/stops/{}", stop.id))
        .json(json!({
            "destination": "Monte Cristo",
            "collection_weekdays": [6, 7],
            "collection_starts_at": "17:00",
            "collection_ends_at": "18:30",
        }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "stops",
        json!({ "id": stop.id, "code": "11172", "destination": "Monte Cristo", "collection_weekdays": [6, 7] }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_stop_can_be_deleted(app: Application) -> laravel::Result<()> {
    let _http = mobilibus();
    let stop = Stop::factory().create().await?;

    app.delete(format!("/stops/{}", stop.id)).await.assert_redirect();

    app.assert_model_missing(&stop).await;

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
