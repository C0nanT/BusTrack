mod common;

use app::console::collect_departures;
use app::models::{Passage, PassageOrigin, PassageStatus, Stop};
use app::seeders;
use common::sao_paulo;
use laravel::db::Json;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;
use laravel::time::civil::{self, date};
use serde_json::Value;

const TRIP: &str = "3172899S700449P104500";
const OTHER_TRIP: &str = "121334S700449P110700";
const LIVE_TRIP: &str = "3172899S700449P103500";
const STOP_SEQUENCE: i32 = 22;

fn board(departures: Vec<Value>) -> Value {
    json!({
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
            "stopSequence": STOP_SEQUENCE,
            "departures": departures,
        }],
        "alerts": [],
    })
}

fn live(trip: &str, time: &str, next_day: bool, gps_time: &str, vehicle_stop_sequence: i32) -> Value {
    json!({
        "tripFeedId": trip,
        "time": time,
        "nextDay": next_day,
        "wa": false,
        "extra": false,
        "positionAge": 10,
        "vehicleId": "23340",
        "gpsTime": gps_time,
        "bearing": 89,
        "stopSequence": vehicle_stop_sequence,
        "delay": 0,
    })
}

fn scheduled(trip: &str, time: &str) -> Value {
    json!({ "tripFeedId": trip, "time": time, "nextDay": false, "wa": true, "extra": false })
}

/// Serves each board in turn, then keeps serving the last one.
fn source(boards: Vec<Value>) -> client::HttpFake {
    let mut sequence = client::sequence();
    let last = boards.last().cloned().unwrap();
    for board in boards {
        sequence = sequence.push(board);
    }
    client::fake()
        .with("mobilibus.com/api/departures*", sequence.when_empty(last))
        .prevent_stray_requests()
}

async fn collect_at(app: &Application, datetime: ZonedDateTime) -> laravel::Result<()> {
    app.travel_to(datetime);
    collect_departures().await
}

async fn not_passed_count() -> laravel::Result<u64> {
    Passage::query()
        .filter(Passage::status.eq(PassageStatus::NotPassed))
        .count()
        .await
}

#[laravel::test]
async fn a_bus_whose_vehicle_moves_past_the_stop_has_passed(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let _http = source(vec![
        board(vec![live(TRIP, "11:04:30", false, "10:59:50", 19)]),
        board(vec![live(TRIP, "11:05:10", false, "11:01:50", 21)]),
        board(vec![live(TRIP, "11:04:50", false, "11:03:50", 23)]),
    ]);

    collect_at(&app, sao_paulo("2026-12-08T11:00:00")).await?;
    collect_at(&app, sao_paulo("2026-12-08T11:02:00")).await?;
    assert_eq!(Passage::query().count().await?, 0);

    collect_at(&app, sao_paulo("2026-12-08T11:04:00")).await?;

    let passages = Passage::query().get().await?;
    assert_eq!(passages.len(), 1);
    let passage = &passages[0];
    assert_eq!(passage.trip_feed_id, TRIP);
    assert_eq!(passage.route_short_name, "670");
    assert_eq!(passage.status, PassageStatus::Passed);
    assert_eq!(passage.origin, PassageOrigin::Gps);
    assert_eq!(passage.operating_on, date(2026, 12, 8));
    assert_eq!(passage.passed_at, Some(sao_paulo("2026-12-08T11:05:10").timestamp()));

    Ok(())
}

#[laravel::test]
async fn a_live_trip_that_leaves_the_response_after_its_expected_time_has_passed(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let without_trip = board(vec![scheduled(OTHER_TRIP, "11:27:04")]);
    let _http = source(vec![
        board(vec![live(TRIP, "11:03:00", false, "10:59:50", 20)]),
        board(vec![live(TRIP, "11:03:40", false, "11:01:50", 21)]),
        without_trip.clone(),
        without_trip,
    ]);

    collect_at(&app, sao_paulo("2026-12-08T11:00:00")).await?;
    collect_at(&app, sao_paulo("2026-12-08T11:02:00")).await?;
    collect_at(&app, sao_paulo("2026-12-08T11:03:10")).await?;
    assert_eq!(
        Passage::query().count().await?,
        0,
        "leaving before the expected time is not certain enough"
    );

    collect_at(&app, sao_paulo("2026-12-08T11:05:00")).await?;

    let passage = Passage::query().first().await?.unwrap();
    assert_eq!(passage.trip_feed_id, TRIP);
    assert_eq!(passage.status, PassageStatus::Passed);
    assert_eq!(passage.origin, PassageOrigin::Gps);
    assert_eq!(passage.passed_at, Some(sao_paulo("2026-12-08T11:03:40").timestamp()));
    assert_eq!(Passage::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_trip_seen_only_as_an_assigned_bus_is_never_passed_by_the_gps(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let without_trip = board(vec![scheduled(OTHER_TRIP, "11:27:04")]);
    let _http = source(vec![
        board(vec![live(TRIP, "11:03:00", false, "10:59:50", -1)]),
        board(vec![live(TRIP, "11:03:00", false, "11:01:50", -1)]),
        without_trip.clone(),
        without_trip,
    ]);

    collect_at(&app, sao_paulo("2026-12-08T11:00:00")).await?;
    collect_at(&app, sao_paulo("2026-12-08T11:02:00")).await?;
    collect_at(&app, sao_paulo("2026-12-08T11:05:00")).await?;
    assert_eq!(Passage::query().count().await?, 0);

    collect_at(&app, sao_paulo("2026-12-08T11:34:00")).await?;

    let passage = Passage::query().first().await?.unwrap();
    assert_eq!(passage.trip_feed_id, TRIP);
    assert_eq!(passage.status, PassageStatus::NoData);
    assert_eq!(passage.passed_at, None);

    Ok(())
}

#[laravel::test]
async fn a_timetable_only_trip_has_no_data_thirty_minutes_after_its_scheduled_time(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let _http = source(vec![
        board(vec![scheduled(TRIP, "11:10:00")]),
        board(vec![scheduled(OTHER_TRIP, "11:47:04")]),
    ]);

    collect_at(&app, sao_paulo("2026-12-08T11:00:00")).await?;
    collect_at(&app, sao_paulo("2026-12-08T11:39:00")).await?;
    assert_eq!(Passage::query().count().await?, 0);

    collect_at(&app, sao_paulo("2026-12-08T11:41:00")).await?;

    let passage = Passage::query().first().await?.unwrap();
    assert_eq!(passage.trip_feed_id, TRIP);
    assert_eq!(passage.status, PassageStatus::NoData);
    assert_eq!(passage.passed_at, None);
    assert_eq!(passage.scheduled_at, Some(sao_paulo("2026-12-08T11:10:00").timestamp()));
    assert_eq!(not_passed_count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn detecting_again_does_not_duplicate_passages(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let _http = source(vec![
        board(vec![
            scheduled(TRIP, "11:10:00"),
            live(LIVE_TRIP, "11:01:00", false, "10:59:50", 20),
        ]),
        board(vec![scheduled(OTHER_TRIP, "11:47:04")]),
    ]);

    collect_at(&app, sao_paulo("2026-12-08T11:00:00")).await?;
    collect_at(&app, sao_paulo("2026-12-08T11:45:00")).await?;
    collect_at(&app, sao_paulo("2026-12-08T11:46:00")).await?;
    collect_at(&app, sao_paulo("2026-12-08T11:47:00")).await?;

    assert_eq!(Passage::query().count().await?, 2);
    assert_eq!(
        Passage::query()
            .filter(Passage::trip_feed_id.eq(TRIP))
            .filter(Passage::status.eq(PassageStatus::NoData))
            .count()
            .await?,
        1
    );
    assert_eq!(
        Passage::query()
            .filter(Passage::trip_feed_id.eq(LIVE_TRIP))
            .filter(Passage::status.eq(PassageStatus::Passed))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn a_passage_the_gps_already_settled_is_left_alone(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let stop = Stop::query().first().await?.unwrap();
    let settled_at = sao_paulo("2026-12-08T11:03:00").timestamp();
    create!(Passage::factory() {
        stop: &stop,
        trip_feed_id: TRIP,
        operating_on: date(2026, 12, 8),
        passed_at: Some(settled_at),
        origin: PassageOrigin::Gps,
        status: PassageStatus::Passed,
    })
    .await?;
    let _http = source(vec![board(vec![live(TRIP, "11:04:50", false, "11:03:50", 23)])]);

    collect_at(&app, sao_paulo("2026-12-08T11:04:00")).await?;

    let passages = Passage::query().get().await?;
    assert_eq!(passages.len(), 1);
    assert_eq!(passages[0].passed_at, Some(settled_at));

    Ok(())
}

#[laravel::test]
async fn a_trip_crossing_midnight_belongs_to_the_day_it_started(app: Application) -> laravel::Result<()> {
    let late_trip = "3172899S700449P234500";
    create!(Stop::factory() {
        source_stop_id: 920652,
        collection_weekdays: Json(vec![1, 2, 3, 4, 5, 6, 7]),
        collection_starts_at: civil::time(0, 0, 0, 0),
        collection_ends_at: civil::time(23, 59, 59, 0),
    })
    .await?;
    let _http = source(vec![
        board(vec![live(late_trip, "00:05:00", true, "23:57:30", 20)]),
        board(vec![live(late_trip, "00:05:30", false, "00:02:30", 21)]),
        board(vec![scheduled(OTHER_TRIP, "11:27:04")]),
    ]);

    collect_at(&app, sao_paulo("2026-12-07T23:58:00")).await?;
    collect_at(&app, sao_paulo("2026-12-08T00:03:00")).await?;
    collect_at(&app, sao_paulo("2026-12-08T00:07:00")).await?;

    let passages = Passage::query().get().await?;
    assert_eq!(passages.len(), 1);
    assert_eq!(passages[0].operating_on, date(2026, 12, 7));
    assert_eq!(passages[0].status, PassageStatus::Passed);
    assert_eq!(
        passages[0].passed_at,
        Some(sao_paulo("2026-12-08T00:05:30").timestamp())
    );

    Ok(())
}

#[laravel::test]
async fn a_failed_query_never_counts_as_the_trip_leaving(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let _http = client::fake()
        .with(
            "mobilibus.com/api/departures*",
            client::sequence()
                .push(board(vec![live(TRIP, "11:03:00", false, "10:59:50", 20)]))
                .when_empty(503),
        )
        .prevent_stray_requests();

    collect_at(&app, sao_paulo("2026-12-08T11:00:00")).await?;
    collect_at(&app, sao_paulo("2026-12-08T11:10:00")).await?;
    collect_at(&app, sao_paulo("2026-12-08T11:50:00")).await?;

    assert_eq!(Passage::query().count().await?, 0);
    assert_eq!(not_passed_count().await?, 0);

    Ok(())
}
