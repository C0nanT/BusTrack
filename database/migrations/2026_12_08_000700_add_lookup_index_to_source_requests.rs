use laravel::db::AnyTransaction;

/// Backs `SourceRequest::latest_for` and `latest_success_for`, which look up one stop on one network by recency.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("source_requests", |table| {
            table.index(["stop_id", "network", "started_at"]);
        })
        .await
}
