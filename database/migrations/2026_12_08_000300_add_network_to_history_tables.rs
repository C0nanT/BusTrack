use laravel::db::AnyTransaction;

/// Everything recorded so far came from the SIM; a line number only means something within its network.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for table in ["predictions", "passages", "source_requests"] {
        tx.schema()
            .alter(table, |table| {
                table.string("network").default("sim");
            })
            .await?;
    }

    tx.schema()
        .alter("hidden_routes", |table| {
            table.string("network").default("sim");
            table.drop_unique(["stop_id", "route_short_name"]);
            table.unique(["stop_id", "network", "route_short_name"]);
        })
        .await
}
