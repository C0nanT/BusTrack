use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stops", |table| {
            table.id();
            table.integer("project_id");
            table.big_integer("source_stop_id");
            table.string("code");
            table.string("name");
            table.string("address");
            table.string("destination");
            table.json("collection_weekdays");
            table.time("collection_starts_at");
            table.time("collection_ends_at");
            table.timestamps();
            table.unique(["project_id", "source_stop_id"]);
        })
        .await
}
