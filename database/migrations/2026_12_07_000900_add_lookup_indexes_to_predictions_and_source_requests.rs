use laravel::db::AnyTransaction;

/// Covers the closest-trip lookup, passage detection and the missed-collection scan over all stops.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("predictions", |table| {
            table.index(["stop_id", "route_short_name", "operating_on"]);
            table.index(["stop_id", "observed_at"]);
            table.index(["observed_at"]);
        })
        .await?;

    tx.schema()
        .alter("source_requests", |table| {
            table.index(["started_at"]);
        })
        .await
}
