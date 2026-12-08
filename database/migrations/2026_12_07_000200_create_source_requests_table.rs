use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("source_requests", |table| {
            table.id();
            table.foreign_id("stop_id").constrained().cascade_on_delete();
            table.string("endpoint");
            table.timestamp("started_at");
            table.big_integer("duration_ms");
            table.string("outcome");
            table.string("failure_reason").nullable();
            table.integer("http_status").nullable();
            table.string("trigger");
            table.integer("trips_count").nullable();
            table.timestamps();
            table.index(["stop_id", "started_at"]);
        })
        .await
}
