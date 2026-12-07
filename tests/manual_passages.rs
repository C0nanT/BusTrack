use app::models::{Passage, PassageOrigin, PassageStatus, Prediction, Stop};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;
use laravel::time::civil::date;

const EARLY: &str = "3172899S700449P100700";
const MIDDLE: &str = "3172899S700449P102700";
const LATE: &str = "3172899S700449P105100";

fn sao_paulo(datetime: &str) -> ZonedDateTime {
    format!("{datetime}-03:00[America/Sao_Paulo]").parse().unwrap()
}

async fn scheduled(stop: &Stop, trip: &str, route: &str, at: &str) -> laravel::Result<()> {
    let at = sao_paulo(&format!("2026-12-08T{at}")).timestamp();
    create!(Prediction::factory() {
        stop: stop,
        trip_feed_id: trip,
        route_short_name: route,
        scheduled_at: Some(at),
        expected_at: at,
        operating_on: Some(date(2026, 12, 8)),
    })
    .await?;

    Ok(())
}

async fn stop_with_three_trips() -> laravel::Result<Stop> {
    let stop = Stop::factory().create().await?;
    scheduled(&stop, EARLY, "670", "10:07:22").await?;
    scheduled(&stop, MIDDLE, "670", "10:27:22").await?;
    scheduled(&stop, LATE, "670", "10:51:18").await?;

    Ok(stop)
}

async fn passage_of(stop: &Stop, trip: &str, origin: PassageOrigin) -> laravel::Result<Option<Passage>> {
    Passage::query()
        .filter(Passage::stop_id.eq(stop.id))
        .filter(Passage::trip_feed_id.eq(trip))
        .filter(Passage::origin.eq(origin))
        .first()
        .await
}

#[laravel::test]
async fn passed_now_records_a_manual_passage_at_the_current_time(app: Application) -> laravel::Result<()> {
    let stop = stop_with_three_trips().await?;
    app.travel_to(sao_paulo("2026-12-08T10:31:05"));

    app.post(format!("/stops/{}/passages", stop.id))
        .from("/")
        .form([("trip_feed_id", MIDDLE)])
        .await
        .assert_redirect_back();

    let passage = passage_of(&stop, MIDDLE, PassageOrigin::Manual).await?.unwrap();
    assert_eq!(passage.status, PassageStatus::Passed);
    assert_eq!(passage.passed_at, Some(laravel::now().timestamp()));
    assert_eq!(passage.route_short_name, "670");
    assert_eq!(passage.operating_on, date(2026, 12, 8));
    assert_eq!(passage.scheduled_at, Some(sao_paulo("2026-12-08T10:27:22").timestamp()));

    Ok(())
}

#[laravel::test]
async fn a_later_note_is_tied_to_the_closest_scheduled_trip_of_the_line(app: Application) -> laravel::Result<()> {
    let stop = stop_with_three_trips().await?;
    scheduled(&stop, "other-line", "760", "10:40:00").await?;

    app.post("/passages")
        .json(json!({
            "stop_id": stop.id,
            "route_short_name": "670",
            "date": "2026-12-08",
            "time": "10:44",
            "status": "passed",
        }))
        .await
        .assert_redirect();

    assert!(passage_of(&stop, EARLY, PassageOrigin::Manual).await?.is_none());
    assert!(passage_of(&stop, MIDDLE, PassageOrigin::Manual).await?.is_none());
    let passage = passage_of(&stop, LATE, PassageOrigin::Manual).await?.unwrap();
    assert_eq!(passage.status, PassageStatus::Passed);
    assert_eq!(passage.passed_at, Some(sao_paulo("2026-12-08T10:44:00").timestamp()));
    assert_eq!(Passage::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_note_that_the_bus_did_not_pass_has_no_time(app: Application) -> laravel::Result<()> {
    let stop = stop_with_three_trips().await?;

    app.post("/passages")
        .json(json!({
            "stop_id": stop.id,
            "route_short_name": "670",
            "date": "2026-12-08",
            "time": "10:25",
            "status": "not_passed",
        }))
        .await
        .assert_redirect();

    let passage = passage_of(&stop, MIDDLE, PassageOrigin::Manual).await?.unwrap();
    assert_eq!(passage.status, PassageStatus::NotPassed);
    assert_eq!(passage.passed_at, None);

    Ok(())
}

#[laravel::test]
async fn without_recorded_predictions_the_trip_comes_from_the_source(app: Application) -> laravel::Result<()> {
    let stop = create!(Stop::factory() { source_stop_id: 920652 }).await?;
    let board = serde_json::from_str::<serde_json::Value>(include_str!("fixtures/departures_332_920652.json")).unwrap();
    let http = client::fake()
        .with("mobilibus.com/api/departures*", board)
        .prevent_stray_requests();
    app.travel_to(sao_paulo("2026-12-07T09:35:06"));

    app.post("/passages")
        .json(json!({
            "stop_id": stop.id,
            "route_short_name": "760",
            "date": "2026-12-07",
            "time": "11:30",
            "status": "passed",
        }))
        .await
        .assert_redirect();

    http.assert_sent_count(1);
    let passage = passage_of(&stop, "121334S700449P110700", PassageOrigin::Manual)
        .await?
        .unwrap();
    assert_eq!(passage.route_short_name, "760");
    assert_eq!(passage.passed_at, Some(sao_paulo("2026-12-07T11:30:00").timestamp()));

    Ok(())
}

#[laravel::test]
async fn a_manual_record_takes_the_place_of_a_no_data_one(app: Application) -> laravel::Result<()> {
    let stop = stop_with_three_trips().await?;
    create!(Passage::factory() {
        stop: &stop,
        trip_feed_id: MIDDLE,
        operating_on: date(2026, 12, 8),
        status: PassageStatus::NoData,
        passed_at: None::<laravel::time::Timestamp>,
        origin: PassageOrigin::Gps,
    })
    .await?;
    app.travel_to(sao_paulo("2026-12-08T10:31:05"));

    app.post(format!("/stops/{}/passages", stop.id))
        .form([("trip_feed_id", MIDDLE)])
        .await
        .assert_redirect();

    assert!(passage_of(&stop, MIDDLE, PassageOrigin::Gps).await?.is_none());
    let passage = passage_of(&stop, MIDDLE, PassageOrigin::Manual).await?.unwrap();
    assert_eq!(passage.status, PassageStatus::Passed);

    Ok(())
}

#[laravel::test]
async fn a_manual_record_sits_beside_a_gps_passage(app: Application) -> laravel::Result<()> {
    let stop = stop_with_three_trips().await?;
    create!(Passage::factory() {
        stop: &stop,
        trip_feed_id: MIDDLE,
        operating_on: date(2026, 12, 8),
        status: PassageStatus::Passed,
        origin: PassageOrigin::Gps,
    })
    .await?;
    app.travel_to(sao_paulo("2026-12-08T10:31:05"));

    app.post(format!("/stops/{}/passages", stop.id))
        .form([("trip_feed_id", MIDDLE)])
        .await
        .assert_redirect();

    let gps = passage_of(&stop, MIDDLE, PassageOrigin::Gps).await?.unwrap();
    assert_eq!(gps.status, PassageStatus::Passed);
    assert!(passage_of(&stop, MIDDLE, PassageOrigin::Manual).await?.is_some());
    assert_eq!(Passage::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn the_list_shows_only_manual_records(app: Application) -> laravel::Result<()> {
    let stop = Stop::factory().create().await?;
    create!(Passage::factory() { stop: &stop, trip_feed_id: "gps-trip", origin: PassageOrigin::Gps }).await?;
    create!(Passage::factory() { stop: &stop, trip_feed_id: "manual-trip", origin: PassageOrigin::Manual }).await?;

    app.get("/passages")
        .await
        .assert_inertia()
        .component("Passages/Index")
        .has_count("passages.data", 1);

    Ok(())
}

async fn manual_note(stop: &Stop, trip: &str) -> laravel::Result<Passage> {
    create!(Passage::factory() {
        stop: stop,
        trip_feed_id: trip,
        operating_on: date(2026, 12, 8),
        scheduled_at: Some(sao_paulo("2026-12-08T10:07:22").timestamp()),
        passed_at: Some(sao_paulo("2026-12-08T10:09:00").timestamp()),
        origin: PassageOrigin::Manual,
        status: PassageStatus::Passed,
    })
    .await
}

#[laravel::test]
async fn a_manual_record_can_be_edited(app: Application) -> laravel::Result<()> {
    let stop = stop_with_three_trips().await?;
    let passage = manual_note(&stop, EARLY).await?;

    app.get(format!("/passages/{}/edit", passage.id))
        .await
        .assert_inertia()
        .component("Passages/Edit")
        .equals("passage.date", "2026-12-08")
        .equals("passage.time", "10:09");

    app.put(format!("/passages/{}", passage.id))
        .json(json!({ "date": "2026-12-08", "time": "10:10", "status": "not_passed" }))
        .await
        .assert_redirect();

    let edited = passage_of(&stop, EARLY, PassageOrigin::Manual).await?.unwrap();
    assert_eq!(edited.status, PassageStatus::NotPassed);
    assert_eq!(edited.passed_at, None);

    app.get(format!("/passages/{}/edit", edited.id))
        .await
        .assert_inertia()
        .equals("passage.time", "10:07");

    Ok(())
}

#[laravel::test]
async fn editing_the_time_ties_the_record_to_the_closest_trip_again(app: Application) -> laravel::Result<()> {
    let stop = stop_with_three_trips().await?;
    let passage = manual_note(&stop, EARLY).await?;

    app.put(format!("/passages/{}", passage.id))
        .json(json!({ "date": "2026-12-08", "time": "10:50", "status": "passed" }))
        .await
        .assert_redirect();

    assert!(passage_of(&stop, EARLY, PassageOrigin::Manual).await?.is_none());
    let moved = passage_of(&stop, LATE, PassageOrigin::Manual).await?.unwrap();
    assert_eq!(moved.passed_at, Some(sao_paulo("2026-12-08T10:50:00").timestamp()));
    assert_eq!(moved.scheduled_at, Some(sao_paulo("2026-12-08T10:51:18").timestamp()));
    assert_eq!(Passage::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn editing_the_date_moves_the_record_to_that_day(app: Application) -> laravel::Result<()> {
    let stop = stop_with_three_trips().await?;
    let next_day = sao_paulo("2026-12-09T10:07:22").timestamp();
    create!(Prediction::factory() {
        stop: &stop,
        trip_feed_id: EARLY,
        route_short_name: "670",
        scheduled_at: Some(next_day),
        expected_at: next_day,
        operating_on: Some(date(2026, 12, 9)),
    })
    .await?;
    let passage = manual_note(&stop, EARLY).await?;

    app.put(format!("/passages/{}", passage.id))
        .json(json!({ "date": "2026-12-09", "time": "10:09", "status": "passed" }))
        .await
        .assert_redirect();

    let moved = Passage::query().first().await?.unwrap();
    assert_eq!(Passage::query().count().await?, 1);
    assert_eq!(moved.operating_on, date(2026, 12, 9));
    assert_eq!(moved.passed_at, Some(sao_paulo("2026-12-09T10:09:00").timestamp()));

    Ok(())
}

#[laravel::test]
async fn an_edit_to_a_day_without_trips_of_the_line_is_rejected(app: Application) -> laravel::Result<()> {
    let stop = stop_with_three_trips().await?;
    let passage = manual_note(&stop, EARLY).await?;
    app.travel_to(sao_paulo("2026-12-10T08:00:00"));

    app.put(format!("/passages/{}", passage.id))
        .from(&format!("/passages/{}/edit", passage.id))
        .json(json!({ "date": "2026-12-01", "time": "10:09", "status": "passed" }))
        .await
        .assert_invalid(&["date"]);

    let unchanged = Passage::find_or_fail(passage.id).await?;
    assert_eq!(unchanged.operating_on, date(2026, 12, 8));

    Ok(())
}

#[laravel::test]
async fn a_manual_record_can_be_deleted(app: Application) -> laravel::Result<()> {
    let stop = Stop::factory().create().await?;
    let passage = create!(Passage::factory() { stop: &stop, origin: PassageOrigin::Manual }).await?;

    app.delete(format!("/passages/{}", passage.id)).await.assert_redirect();

    assert_eq!(Passage::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn gps_passages_cannot_be_edited_or_deleted_here(app: Application) -> laravel::Result<()> {
    let stop = Stop::factory().create().await?;
    let passage = create!(Passage::factory() { stop: &stop, origin: PassageOrigin::Gps }).await?;

    app.get(format!("/passages/{}/edit", passage.id))
        .await
        .assert_status(404);
    app.put(format!("/passages/{}", passage.id))
        .json(json!({ "date": "2026-12-08", "time": "10:40", "status": "not_passed" }))
        .await
        .assert_status(404);
    app.delete(format!("/passages/{}", passage.id)).await.assert_status(404);

    let unchanged = Passage::find_or_fail(passage.id).await?;
    assert_eq!(unchanged.status, PassageStatus::Passed);

    Ok(())
}

#[laravel::test]
async fn the_date_and_time_are_required(app: Application) -> laravel::Result<()> {
    let stop = stop_with_three_trips().await?;

    app.post("/passages")
        .from("/passages/create")
        .json(json!({ "stop_id": stop.id, "route_short_name": "670", "status": "passed" }))
        .await
        .assert_invalid(&["date", "time"]);

    assert_eq!(Passage::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_line_must_exist_at_the_stop(app: Application) -> laravel::Result<()> {
    let stop = stop_with_three_trips().await?;
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", json!({ "trips": [] }))
        .prevent_stray_requests();
    app.travel_to(sao_paulo("2026-12-08T10:31:05"));

    app.post("/passages")
        .from("/passages/create")
        .json(json!({
            "stop_id": stop.id,
            "route_short_name": "999",
            "date": "2026-12-08",
            "time": "10:30",
            "status": "passed",
        }))
        .await
        .assert_invalid(&["route_short_name"]);

    assert_eq!(Passage::query().count().await?, 0);

    Ok(())
}
