use laravel::db::AnyTransaction;

/// The unique index starts with stop and trip, so it cannot filter a stop's passages by period.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("passages", |table| {
            table.index(["stop_id", "operating_on"]);
        })
        .await
}
