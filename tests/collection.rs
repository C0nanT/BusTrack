mod common;

use app::console::collect_departures;
use app::models::{FailureReason, Network, Outcome, Prediction, SourceRequest, Stop, Trigger};
use app::seeders;
use common::{board, departures_920652, departures_calls, fake_source, sao_paulo, scheduled};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

const FIXTURE_DEPARTURES: u64 = 24;

const TUESDAY: &str = "2026-12-08";

#[laravel::test]
async fn collects_while_the_arrivals_page_was_seen_in_the_last_thirty_minutes(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .prevent_stray_requests();
    app.travel_to(sao_paulo(&format!("{TUESDAY}T11:05:00")));
    Stop::keep_collecting(laravel::now().timestamp()).await?;

    collect_departures().await?;

    http.assert_sent_count(1);
    let request = SourceRequest::query().first().await?.unwrap();
    assert_eq!(request.trigger, Trigger::Automatic);
    assert_eq!(request.outcome, Outcome::Success);
    assert_eq!(request.network, Network::Sim);

    let predictions = Prediction::query().get().await?;
    assert_eq!(predictions.len() as u64, FIXTURE_DEPARTURES);
    assert!(predictions.iter().all(|prediction| prediction.network == Network::Sim));
    assert!(
        predictions
            .iter()
            .all(|prediction| prediction.trigger == Trigger::Automatic)
    );
    assert!(
        predictions
            .iter()
            .all(|prediction| prediction.observed_at == laravel::now().timestamp())
    );

    let live = Prediction::query()
        .filter(Prediction::trip_feed_id.eq("3172899S700449P091700"))
        .first()
        .await?
        .unwrap();
    assert_eq!(live.route_short_name, "670");
    assert!(live.live);
    assert_eq!(live.vehicle_id.as_deref(), Some("23340"));
    assert_eq!(live.expected_at, sao_paulo(&format!("{TUESDAY}T09:38:38")).timestamp());
    assert_eq!(live.gps_at, Some(sao_paulo(&format!("{TUESDAY}T09:34:44")).timestamp()));
    assert_eq!(live.scheduled_at, None);

    let scheduled = Prediction::query()
        .filter(Prediction::trip_feed_id.eq("3172899S700449P100700"))
        .first()
        .await?
        .unwrap();
    assert!(!scheduled.live);
    assert_eq!(scheduled.vehicle_id, None);
    assert_eq!(scheduled.gps_at, None);
    assert_eq!(
        scheduled.scheduled_at,
        Some(sao_paulo(&format!("{TUESDAY}T10:27:22")).timestamp())
    );
    assert_eq!(
        scheduled.expected_at,
        sao_paulo(&format!("{TUESDAY}T10:27:22")).timestamp()
    );

    Ok(())
}

#[laravel::test]
async fn an_assigned_bus_is_recorded_as_not_live_with_its_vehicle(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .prevent_stray_requests();
    app.travel_to(sao_paulo(&format!("{TUESDAY}T11:05:00")));
    Stop::keep_collecting(laravel::now().timestamp()).await?;

    collect_departures().await?;

    let assigned = Prediction::query()
        .filter(Prediction::trip_feed_id.eq("3172899S700449P094300"))
        .first()
        .await?
        .unwrap();
    assert!(!assigned.live);
    assert_eq!(assigned.vehicle_id.as_deref(), Some("4416"));
    assert_eq!(assigned.vehicle_stop_sequence, Some(-1));
    assert_eq!(
        assigned.scheduled_at,
        Some(sao_paulo(&format!("{TUESDAY}T10:05:14")).timestamp())
    );

    Ok(())
}

#[laravel::test]
async fn a_departure_with_a_gps_time_but_no_vehicle_is_recorded_as_scheduled(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let mut departure = scheduled("3172899S700449P100700", "11:30:00");
    departure["gpsTime"] = json!("11:00:00");
    let _http = client::fake()
        .with("mobilibus.com/api/departures*", board(vec![departure]))
        .prevent_stray_requests();
    app.travel_to(sao_paulo(&format!("{TUESDAY}T11:05:00")));
    Stop::keep_collecting(laravel::now().timestamp()).await?;

    collect_departures().await?;

    let prediction = Prediction::query().first().await?.unwrap();
    assert!(!prediction.live);
    assert_eq!(prediction.vehicle_id, None);
    assert_eq!(
        prediction.scheduled_at,
        Some(sao_paulo(&format!("{TUESDAY}T11:30:00")).timestamp())
    );

    Ok(())
}

#[laravel::test]
async fn does_not_collect_before_the_arrivals_page_is_seen(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let http = fake_source();
    app.travel_to(sao_paulo(&format!("{TUESDAY}T11:05:00")));

    collect_departures().await?;

    http.assert_sent_count(0);
    assert_eq!(Prediction::query().count().await?, 0);
    assert_eq!(SourceRequest::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn collection_stops_thirty_minutes_after_the_last_visit(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let http = fake_source();
    app.travel_to(sao_paulo(&format!("{TUESDAY}T15:00:00")));
    Stop::keep_collecting(laravel::now().timestamp()).await?;

    app.travel_to(sao_paulo(&format!("{TUESDAY}T15:29:59")));
    collect_departures().await?;
    http.assert_sent_count(1);

    app.travel_to(sao_paulo(&format!("{TUESDAY}T15:30:00")));
    collect_departures().await?;
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn each_visit_to_the_arrivals_page_moves_the_end_to_thirty_minutes_later(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let _http = fake_source();
    let collecting_until = || async { Stop::query().first().await.unwrap().unwrap().collecting_until };

    app.travel_to(sao_paulo(&format!("{TUESDAY}T15:00:00")));
    app.get("/").await.assert_ok();
    assert_eq!(
        collecting_until().await,
        Some(sao_paulo(&format!("{TUESDAY}T15:30:00")).timestamp())
    );

    app.travel_to(sao_paulo(&format!("{TUESDAY}T15:20:00")));
    app.get("/").await.assert_ok();
    assert_eq!(
        collecting_until().await,
        Some(sao_paulo(&format!("{TUESDAY}T15:50:00")).timestamp())
    );

    Ok(())
}

#[laravel::test]
async fn opening_the_page_records_adhoc_predictions(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let _http = fake_source();
    app.travel_to(sao_paulo(&format!("{TUESDAY}T15:00:00")));

    app.get("/").await.assert_ok();

    let predictions = Prediction::query().get().await?;
    assert_eq!(predictions.len() as u64, FIXTURE_DEPARTURES);
    assert!(
        predictions
            .iter()
            .all(|prediction| prediction.trigger == Trigger::Adhoc)
    );

    Ok(())
}

#[laravel::test]
async fn the_task_records_a_query_reused_from_the_page_as_automatic_predictions(
    app: Application,
) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let http = fake_source();
    app.travel_to(sao_paulo(&format!("{TUESDAY}T11:05:00")));
    Stop::keep_collecting(laravel::now().timestamp()).await?;

    app.get("/").await.assert_ok();
    app.travel(20.seconds());
    collect_departures().await?;

    assert_eq!(departures_calls(&http), 1);
    let departures_requests = || SourceRequest::query().filter(SourceRequest::endpoint.like("%/departures%"));
    let request = departures_requests().first().await?.unwrap();
    assert_eq!(departures_requests().count().await?, 1);
    assert_eq!(request.trigger, Trigger::Adhoc);
    let automatic = Prediction::query()
        .filter(Prediction::trigger.eq(Trigger::Automatic))
        .get()
        .await?;
    assert_eq!(automatic.len() as u64, FIXTURE_DEPARTURES);
    assert!(
        automatic
            .iter()
            .all(|prediction| prediction.source_request_id == request.id)
    );
    assert!(
        automatic
            .iter()
            .all(|prediction| prediction.observed_at == laravel::now().timestamp())
    );

    app.travel(40.seconds());
    collect_departures().await?;

    assert_eq!(departures_calls(&http), 2);
    assert_eq!(Prediction::query().count().await?, 3 * FIXTURE_DEPARTURES);

    Ok(())
}

#[laravel::test]
async fn the_page_reusing_a_recent_query_records_nothing_new(app: Application) -> laravel::Result<()> {
    app.seed(seeders::initial_stop).await;
    let http = fake_source();
    app.travel_to(sao_paulo(&format!("{TUESDAY}T11:05:00")));
    Stop::keep_collecting(laravel::now().timestamp()).await?;

    collect_departures().await?;
    app.travel(20.seconds());
    app.get("/").await.assert_ok();

    assert_eq!(departures_calls(&http), 1);
    assert_eq!(Prediction::query().count().await?, FIXTURE_DEPARTURES);

    Ok(())
}

#[laravel::test]
async fn a_source_failure_is_recorded_and_the_other_stops_are_still_collected(app: Application) -> laravel::Result<()> {
    let failing = create!(Stop::factory() { source_stop_id: 111111 }).await?;
    let working = create!(Stop::factory() { source_stop_id: 920652 }).await?;
    let http = client::fake()
        .with("mobilibus.com/api/departures*stop_id=111111", 503)
        .with("mobilibus.com/api/departures*", departures_920652())
        .prevent_stray_requests();
    app.travel_to(sao_paulo(&format!("{TUESDAY}T11:05:00")));
    Stop::keep_collecting(laravel::now().timestamp()).await?;

    collect_departures().await?;

    http.assert_sent_count(2);
    let failure = SourceRequest::query()
        .filter(SourceRequest::stop_id.eq(failing.id))
        .first()
        .await?
        .unwrap();
    assert_eq!(failure.outcome, Outcome::Failure);
    assert_eq!(failure.failure_reason, Some(FailureReason::Http));
    assert_eq!(failure.http_status, Some(503));
    assert_eq!(failure.trigger, Trigger::Automatic);

    assert_eq!(
        Prediction::query()
            .filter(Prediction::stop_id.eq(failing.id))
            .count()
            .await?,
        0
    );
    assert_eq!(
        Prediction::query()
            .filter(Prediction::stop_id.eq(working.id))
            .count()
            .await?,
        FIXTURE_DEPARTURES
    );

    Ok(())
}
