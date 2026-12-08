mod common;

use app::models::{Outcome, SourceRequest};
use app::seeders;
use common::{departures_920652, sao_paulo, trip_details_3172899};
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;
use serde_json::{Value, json};

const LIVE_TRIP: &str = "3172899S700449P091700";
const ASSIGNED_TRIP: &str = "3172899S700449P094300";
const SCHEDULED_TRIP: &str = "3172899S700449P100700";

fn monday(time: &str) -> ZonedDateTime {
    sao_paulo(&format!("2026-12-07T{time}"))
}

/// The captured details, with the first vehicle replaced by bus 23340 as seen on the board at 09:34:36.
fn trip_details_with_live_bus() -> Value {
    let mut details = trip_details_3172899();
    details["vehicles"][0]["vehicleId"] = json!("23340");
    details["vehicles"][0]["positionTime"] = json!("2026-12-07T09:34:36.000Z");
    details
}

#[laravel::test]
async fn the_requested_trip_brings_its_route_stop_and_bus(app: Application) {
    app.seed(seeders::initial_stop).await;
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .with("mobilibus.com/api/trip-details*", trip_details_with_live_bus());
    app.travel_to(monday("09:35:06"));

    app.get(format!("/?trip={LIVE_TRIP}"))
        .await
        .assert_inertia()
        .equals("map.tripFeedId", LIVE_TRIP)
        .equals("map.failed", false)
        .equals("map.color", "#27ae60")
        .has_count("map.path", 240)
        .equals("map.path.0", json!([-27.59162, -48.59804]))
        .equals("map.path.239", json!([-27.59927, -48.55346]))
        .equals("map.stop", json!({ "lat": -27.598409, "lng": -48.578141 }))
        .equals("map.bus.vehicleId", "23340")
        .equals("map.bus.lat", -27.595797)
        .equals("map.bus.lng", -48.573814)
        .equals("map.bus.heading", 16)
        .equals("map.bus.ageSeconds", 30);
}

#[laravel::test]
async fn a_live_trip_whose_vehicle_is_not_in_the_details_has_no_bus(app: Application) {
    app.seed(seeders::initial_stop).await;
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .with("mobilibus.com/api/trip-details*", trip_details_3172899());
    app.travel_to(monday("09:35:06"));

    app.get(format!("/?trip={LIVE_TRIP}"))
        .await
        .assert_inertia()
        .equals("map.tripFeedId", LIVE_TRIP)
        .equals("map.status", "live")
        .equals("map.bus", Value::Null)
        .has_count("map.path", 240);
}

#[laravel::test]
async fn an_assigned_bus_has_no_bus_on_the_map(app: Application) {
    app.seed(seeders::initial_stop).await;
    let mut details = trip_details_with_live_bus();
    details["vehicles"][0]["vehicleId"] = json!("4416");
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .with("mobilibus.com/api/trip-details*", details);
    app.travel_to(monday("09:35:06"));

    app.get(format!("/?trip={ASSIGNED_TRIP}"))
        .await
        .assert_inertia()
        .equals("map.tripFeedId", ASSIGNED_TRIP)
        .equals("map.status", "assigned")
        .equals("map.bus", Value::Null)
        .has_count("map.path", 240);
}

#[laravel::test]
async fn without_a_trip_the_map_skips_an_assigned_bus_for_a_live_one(app: Application) {
    app.seed(seeders::initial_stop).await;
    let departure = |trip: &str, time: &str, vehicle: &str, vehicle_stop_sequence: i32| {
        json!({
            "tripFeedId": trip,
            "time": time,
            "nextDay": false,
            "wa": false,
            "extra": false,
            "vehicleId": vehicle,
            "gpsTime": "09:34:44",
            "bearing": 89,
            "stopSequence": vehicle_stop_sequence,
            "delay": 0,
        })
    };
    let board = json!({
        "stopName": "Avenida Governador Ivo Silveira ",
        "time": 0,
        "tzOffset": -3,
        "trips": [{
            "tripId": 3172899,
            "headsign": "TICEN",
            "directionId": 0,
            "routeId": 1,
            "shortName": "670",
            "longName": "Monte Cristo",
            "color": "#27ae60",
            "ac": false,
            "stopSequence": 22,
            "departures": [
                departure(ASSIGNED_TRIP, "09:50:00", "4416", -1),
                departure(LIVE_TRIP, "10:00:00", "23340", 19),
            ],
        }],
        "alerts": [],
    });
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", board)
        .with("mobilibus.com/api/trip-details*", trip_details_with_live_bus());
    app.travel_to(monday("09:35:06"));

    app.get("/")
        .await
        .assert_inertia()
        .equals("stops.0.arrivals.0.status", "assigned")
        .equals("map.tripFeedId", LIVE_TRIP)
        .equals("map.status", "live");
}

#[laravel::test]
async fn a_scheduled_trip_has_no_bus(app: Application) {
    app.seed(seeders::initial_stop).await;
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .with("mobilibus.com/api/trip-details*", trip_details_with_live_bus());
    app.travel_to(monday("09:35:06"));

    app.get(format!("/?trip={SCHEDULED_TRIP}"))
        .await
        .assert_inertia()
        .equals("map.tripFeedId", SCHEDULED_TRIP)
        .equals("map.status", "scheduled")
        .equals("map.bus", Value::Null)
        .has_count("map.path", 240);
}

#[laravel::test]
async fn without_a_trip_the_map_follows_the_first_live_item(app: Application) {
    app.seed(seeders::initial_stop).await;
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .with("mobilibus.com/api/trip-details*", trip_details_with_live_bus());
    app.travel_to(monday("09:35:06"));

    app.get("/")
        .await
        .assert_inertia()
        .equals("map.tripFeedId", LIVE_TRIP)
        .equals("map.bus.vehicleId", "23340");
}

#[laravel::test]
async fn without_a_trip_or_live_items_the_map_follows_the_first_item_without_a_bus(app: Application) {
    app.seed(seeders::initial_stop).await;
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .with("mobilibus.com/api/trip-details*", trip_details_with_live_bus());
    app.travel_to(monday("13:30:00"));

    app.get("/")
        .await
        .assert_inertia()
        .equals("stops.0.arrivals.0.status", "scheduled")
        .equals("map.tripFeedId", "121334S700449P161300")
        .equals("map.bus", Value::Null)
        .has_count("map.path", 240);
}

#[laravel::test]
async fn trip_details_calls_are_recorded_and_reused_for_thirty_seconds(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .with("mobilibus.com/api/trip-details*", trip_details_with_live_bus());
    app.travel_to(monday("09:35:06"));

    app.get("/").await.assert_ok();
    app.travel(20.seconds());
    app.get("/").await.assert_inertia().equals("map.bus.ageSeconds", 50);

    let recorded = || SourceRequest::query().filter(SourceRequest::endpoint.like("%trip-details%"));
    let requests = recorded().get().await?;
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].outcome, Outcome::Success);
    http.assert_sent(|request| request.url().contains("project_id=332") && request.url().contains("trip_id=3172899"));

    app.travel(11.seconds());
    app.get("/").await.assert_ok();
    assert_eq!(recorded().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn a_failed_trip_details_call_puts_the_map_in_error_and_keeps_the_list(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .with(
            "mobilibus.com/api/trip-details*",
            client::sequence()
                .push(client::response().status(503))
                .push(client::response().body("")),
        );
    app.travel_to(monday("09:35:06"));

    for _ in 0..2 {
        app.get("/")
            .await
            .assert_inertia()
            .equals("map.failed", true)
            .equals("map.tripFeedId", LIVE_TRIP)
            .equals("map.bus", Value::Null)
            .has_count("map.path", 0)
            .has_count("stops.0.arrivals", 3)
            .equals("stops.0.sourceFailure", Value::Null);
        app.travel(31.seconds());
    }

    let failures = SourceRequest::query()
        .filter(SourceRequest::endpoint.like("%trip-details%"))
        .filter(SourceRequest::outcome.eq(Outcome::Failure))
        .count()
        .await?;
    assert_eq!(failures, 2);

    Ok(())
}

#[laravel::test]
async fn a_failed_trip_details_call_is_reused_for_thirty_seconds(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .with(
            "mobilibus.com/api/trip-details*",
            client::sequence()
                .push(client::response().status(503))
                .push(trip_details_with_live_bus()),
        );
    app.travel_to(monday("09:35:06"));
    let trip_details_calls = || {
        http.sent()
            .iter()
            .filter(|request| request.url().contains("mobilibus.com/api/trip-details"))
            .count()
    };

    app.get("/").await.assert_inertia().equals("map.failed", true);
    app.travel(20.seconds());
    app.get("/").await.assert_inertia().equals("map.failed", true);

    assert_eq!(trip_details_calls(), 1);
    let recorded = SourceRequest::query().filter(SourceRequest::endpoint.like("%trip-details%"));
    assert_eq!(recorded.count().await?, 1);

    app.travel(11.seconds());
    app.get("/").await.assert_inertia().equals("map.failed", false);
    assert_eq!(trip_details_calls(), 2);

    Ok(())
}

#[laravel::test]
async fn the_map_can_be_reloaded_alone(app: Application) {
    app.seed(seeders::initial_stop).await;
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .with("mobilibus.com/api/trip-details*", trip_details_with_live_bus());
    app.travel_to(monday("09:35:06"));

    let page = app.get("/").await.assert_inertia();
    app.travel(31.seconds());

    page.reload_only(&["map"])
        .await
        .equals("map.tripFeedId", LIVE_TRIP)
        .equals("map.bus.ageSeconds", 61)
        .missing("stops");
}
