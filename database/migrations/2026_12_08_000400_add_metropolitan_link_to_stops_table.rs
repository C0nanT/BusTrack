use laravel::db::AnyTransaction;

/// A stop may be paired with the metropolitan stop that stands at the same place.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("stops", |table| {
            table.big_integer("metropolitan_stop_id").nullable();
            table.string("metropolitan_code").nullable();
            table.string("metropolitan_name").nullable();
            table.string("metropolitan_destination").nullable();
        })
        .await
}
