use app::models::{Network, Passage, PassageOrigin, Stop};
use laravel::model::create;
use laravel::testing::prelude::*;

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

#[laravel::test]
async fn the_list_shows_the_network_of_each_record(app: Application) -> laravel::Result<()> {
    let stop = Stop::factory().create().await?;
    create!(Passage::factory() {
        stop: &stop,
        network: Network::Metropolitan,
        trip_feed_id: "metro",
        origin: PassageOrigin::Manual,
    })
    .await?;

    app.get("/passages")
        .await
        .assert_inertia()
        .equals("passages.data.0.network", "metropolitan");

    Ok(())
}

#[laravel::test]
async fn passages_cannot_be_written_from_the_app(app: Application) -> laravel::Result<()> {
    let stop = Stop::factory().create().await?;
    let passage = create!(Passage::factory() { stop: &stop, origin: PassageOrigin::Manual }).await?;

    app.get("/passages/create").await.assert_client_error();
    app.post("/passages").await.assert_client_error();
    app.put(format!("/passages/{}", passage.id)).await.assert_client_error();
    app.delete(format!("/passages/{}", passage.id))
        .await
        .assert_client_error();
    app.post(format!("/stops/{}/passages", stop.id))
        .await
        .assert_client_error();
    assert_eq!(Passage::query().count().await?, 1);

    Ok(())
}
