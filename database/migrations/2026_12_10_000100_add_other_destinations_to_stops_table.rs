use laravel::db::AnyTransaction;

/// A stop may follow buses to more than one destination, such as a route and its variant through another street.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("stops", |table| {
            table.jsonb("other_destinations").default("[]");
        })
        .await
}
