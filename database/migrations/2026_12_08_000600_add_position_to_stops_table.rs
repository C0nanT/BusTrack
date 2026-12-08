use laravel::db::AnyTransaction;

/// The position lets the metropolitan stops standing nearby be suggested when editing; older stops get it on their next edit.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("stops", |table| {
            table.double("lat").nullable();
            table.double("lng").nullable();
        })
        .await
}
