use laravel::db::AnyTransaction;

/// Collection follows the last visit to the arrivals page instead of a fixed weekly window.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("stops", |table| {
            table.drop_column("collection_weekdays");
            table.drop_column("collection_starts_at");
            table.drop_column("collection_ends_at");
            table.timestamp("collecting_until").nullable();
        })
        .await
}
