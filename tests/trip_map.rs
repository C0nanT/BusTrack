mod common;

use app::models::{Outcome, SourceRequest};
use app::seeders;
use common::{
    assigned, board, departures_625_28455621, departures_920652, live, sao_paulo, scheduled, trip_details_625_4714394,
    trip_details_3172899,
};
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;
use serde_json::{Value, json};

const LIVE_TRIP: &str = "3172899S700449P091700";
const ASSIGNED_TRIP: &str = "3172899S700449P094300";
const SCHEDULED_TRIP: &str = "3172899S700449P100700";
const METROPOLITAN_TRIP: &str = "13231S90P161000";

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
    let board = board(vec![
        assigned(ASSIGNED_TRIP, "09:50:00", "4416"),
        live(LIVE_TRIP, "10:00:00", false, "09:34:44", 19),
    ]);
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
            .has_count("stops.0.sourceFailures", 0);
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

#[laravel::test]
async fn the_map_brings_every_live_bus_of_the_list(app: Application) {
    app.seed(seeders::initial_stop).await;
    let mut second = live(SCHEDULED_TRIP, "10:07:00", false, "09:34:50", 5);
    second["vehicleId"] = json!("34421");
    let board = board(vec![
        live(LIVE_TRIP, "09:40:00", false, "09:34:44", 19),
        assigned(ASSIGNED_TRIP, "09:50:00", "4416"),
        second,
    ]);
    let mut details = trip_details_with_live_bus();
    details["vehicles"][1]["positionTime"] = json!("2026-12-07T09:34:50.000Z");
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", board)
        .with("mobilibus.com/api/trip-details*", details);
    app.travel_to(monday("09:35:06"));

    app.get(format!("/?trip={ASSIGNED_TRIP}"))
        .await
        .assert_inertia()
        .equals("map.tripFeedId", ASSIGNED_TRIP)
        .equals("map.bus", Value::Null)
        .has_count("map.buses", 2)
        .equals("map.buses.0.tripFeedId", LIVE_TRIP)
        .equals("map.buses.0.routeShortName", "670")
        .equals("map.buses.0.vehicleId", "23340")
        .equals("map.buses.1.tripFeedId", SCHEDULED_TRIP)
        .equals("map.buses.1.vehicleId", "34421")
        .equals("map.buses.1.ageSeconds", 16);
}

#[laravel::test]
async fn each_live_bus_brings_the_route_ahead_of_it_up_to_the_stop(app: Application) {
    app.seed(seeders::initial_stop).await;
    let mut details = trip_details_with_live_bus();
    // The route's 41st point, 123 points before the one nearest the stop.
    details["vehicles"][0]["lat"] = json!(-27.58921);
    details["vehicles"][0]["lng"] = json!(-48.59746);
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .with("mobilibus.com/api/trip-details*", details);
    app.travel_to(monday("09:35:06"));

    app.get(format!("/?trip={LIVE_TRIP}"))
        .await
        .assert_inertia()
        .has_count("map.buses.0.path", 125)
        .equals("map.buses.0.path.0", json!([-27.58921, -48.59746]))
        .equals("map.buses.0.path.124", json!([-27.59847, -48.57824]));
}

/// Live departures of four buses, listed out of order, with details that place each of them.
fn four_live_buses() -> (Value, Value) {
    let trips = [
        ("d", "10:20:00", "4"),
        ("a", "09:40:00", "1"),
        ("c", "10:05:00", "3"),
        ("b", "09:50:00", "2"),
    ];
    let mut details = trip_details_with_live_bus();
    let vehicle = details["vehicles"][0].clone();
    details["vehicles"] = trips
        .iter()
        .map(|(_, _, id)| {
            let mut vehicle = vehicle.clone();
            vehicle["vehicleId"] = json!(id);
            vehicle
        })
        .collect();
    let departures = trips
        .iter()
        .map(|(trip, time, id)| {
            let mut departure = live(trip, time, false, "09:34:44", 19);
            departure["vehicleId"] = json!(id);
            departure
        })
        .collect();

    (board(departures), details)
}

#[laravel::test]
async fn the_map_shows_only_the_three_live_buses_due_first_soonest_first(app: Application) {
    app.seed(seeders::initial_stop).await;
    let (board, details) = four_live_buses();
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", board)
        .with("mobilibus.com/api/trip-details*", details);
    app.travel_to(monday("09:35:06"));

    app.get("/")
        .await
        .assert_inertia()
        .has_count("map.buses", 3)
        .equals("map.buses.0.tripFeedId", "a")
        .equals("map.buses.1.tripFeedId", "b")
        .equals("map.buses.2.tripFeedId", "c");
}

#[laravel::test]
async fn a_selected_live_bus_due_later_joins_the_three_first(app: Application) {
    app.seed(seeders::initial_stop).await;
    let (board, details) = four_live_buses();
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", board)
        .with("mobilibus.com/api/trip-details*", details);
    app.travel_to(monday("09:35:06"));

    app.get("/?trip=d")
        .await
        .assert_inertia()
        .has_count("map.buses", 4)
        .equals("map.buses.2.tripFeedId", "c")
        .equals("map.buses.3.tripFeedId", "d");
}

/// A linked stop, its SIM trip and the metropolitan board, where the 16h58 metropolitan trip is live.
async fn linked_stop_with_live_metropolitan_bus(app: &Application) -> Value {
    app.seed(seeders::initial_stop).await;
    app.seed(seeders::metropolitan_link).await;
    let mut metropolitan = departures_625_28455621();
    metropolitan["trips"][0]["departures"][0] = live(METROPOLITAN_TRIP, "16:58:18", false, "16:50:44", 19);
    metropolitan
}

#[laravel::test]
async fn a_metropolitan_trip_asks_the_details_of_project_625_and_shows_its_route_and_stop(app: Application) {
    app.seed(seeders::initial_stop).await;
    app.seed(seeders::metropolitan_link).await;
    let http = client::fake()
        .with(
            "mobilibus.com/api/departures*project_id=332*",
            board(vec![scheduled("3172899S700449P170000", "17:00:00")]),
        )
        .with(
            "mobilibus.com/api/departures*project_id=625*",
            departures_625_28455621(),
        )
        .with("mobilibus.com/api/trip-details*", trip_details_625_4714394());
    app.travel_to(sao_paulo("2026-12-08T16:51:00"));

    app.get(format!("/?trip={METROPOLITAN_TRIP}&network=metropolitan"))
        .await
        .assert_inertia()
        .equals("map.tripFeedId", METROPOLITAN_TRIP)
        .equals("map.failed", false)
        .equals("map.status", "scheduled")
        .equals("map.color", "#c6ebd1")
        .has_count("map.path", 437)
        .equals("map.path.0", json!([-27.67925, -48.69216]))
        .equals("map.path.436", json!([-27.59897, -48.55372]))
        .equals("map.stop", json!({ "lat": -27.59844374, "lng": -48.57813388 }))
        .equals("map.bus", Value::Null);

    http.assert_sent(|request| request.url().contains("project_id=625") && request.url().contains("trip_id=4714394"));
}

#[laravel::test]
async fn a_live_metropolitan_trip_whose_details_list_no_vehicle_has_no_bus_and_no_error(app: Application) {
    let board_with_live_bus = linked_stop_with_live_metropolitan_bus(&app).await;
    let _http = client::fake()
        .with(
            "mobilibus.com/api/departures*project_id=332*",
            board(vec![scheduled("3172899S700449P170000", "17:00:00")]),
        )
        .with("mobilibus.com/api/departures*project_id=625*", board_with_live_bus)
        .with("mobilibus.com/api/trip-details*", trip_details_625_4714394());
    app.travel_to(sao_paulo("2026-12-08T16:51:00"));

    app.get("/")
        .await
        .assert_inertia()
        .equals("map.tripFeedId", METROPOLITAN_TRIP)
        .equals("map.failed", false)
        .equals("map.status", "live")
        .equals("map.bus", Value::Null)
        .has_count("map.buses", 0)
        .has_count("map.path", 437);
}

#[laravel::test]
async fn a_feed_id_shared_by_both_networks_picks_the_trip_of_the_requested_network(app: Application) {
    app.seed(seeders::initial_stop).await;
    app.seed(seeders::metropolitan_link).await;
    let _http = client::fake()
        .with(
            "mobilibus.com/api/departures*project_id=332*",
            board(vec![scheduled(METROPOLITAN_TRIP, "16:55:00")]),
        )
        .with(
            "mobilibus.com/api/departures*project_id=625*",
            departures_625_28455621(),
        )
        .with("mobilibus.com/api/trip-details*project_id=332*", trip_details_3172899())
        .with(
            "mobilibus.com/api/trip-details*project_id=625*",
            trip_details_625_4714394(),
        );
    app.travel_to(sao_paulo("2026-12-08T16:51:00"));

    app.get(format!("/?trip={METROPOLITAN_TRIP}&network=metropolitan"))
        .await
        .assert_inertia()
        .equals("map.network", "metropolitan")
        .equals("map.color", "#c6ebd1");

    app.get(format!("/?trip={METROPOLITAN_TRIP}"))
        .await
        .assert_inertia()
        .equals("map.network", "sim")
        .equals("map.color", "#27ae60");
}
