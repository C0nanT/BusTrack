use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("predictions", |table| {
            table.id();
            table.foreign_id("stop_id").constrained().cascade_on_delete();
            table.foreign_id("source_request_id").constrained().cascade_on_delete();
            table.string("trip_feed_id");
            table.string("route_short_name");
            table.timestamp("scheduled_at").nullable();
            table.timestamp("expected_at");
            table.boolean("live");
            table.string("vehicle_id").nullable();
            table.timestamp("gps_at").nullable();
            table.timestamp("observed_at");
            table.string("trigger");
            table.timestamps();
            table.index(["stop_id", "trip_feed_id"]);
        })
        .await
}
