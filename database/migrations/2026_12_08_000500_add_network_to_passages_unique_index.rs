use laravel::db::AnyTransaction;

/// A trip feed id only identifies a trip within its network.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("passages", |table| {
            table.drop_unique(["stop_id", "trip_feed_id", "operating_on", "origin"]);
            table.unique(["stop_id", "network", "trip_feed_id", "operating_on", "origin"]);
        })
        .await
}
