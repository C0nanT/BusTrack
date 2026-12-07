use laravel::db::AnyTransaction;

/// Looking up a stop that is not registered yet also calls the source, and that call is logged too.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("source_requests", |table| {
            table.foreign_id("stop_id").nullable().change();
        })
        .await
}
