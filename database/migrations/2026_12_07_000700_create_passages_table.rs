use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("predictions", |table| {
            table.integer("stop_sequence").nullable();
            table.integer("vehicle_stop_sequence").nullable();
            table.date("operating_on").nullable();
        })
        .await?;

    tx.schema()
        .create("passages", |table| {
            table.id();
            table.foreign_id("stop_id").constrained().cascade_on_delete();
            table.string("trip_feed_id");
            table.string("route_short_name");
            table.date("operating_on");
            table.timestamp("scheduled_at").nullable();
            table.string("status");
            table.timestamp("passed_at").nullable();
            table.string("origin");
            table.timestamps();
            // A manual record sits beside the GPS one for the same trip, never in place of it.
            table.unique(["stop_id", "trip_feed_id", "operating_on", "origin"]);
        })
        .await
}
