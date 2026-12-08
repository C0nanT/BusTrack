use laravel::db::AnyTransaction;

/// A bus assigned to a trip that has not started (`vehicle_stop_sequence` -1) is not live; it keeps its timetable time.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "UPDATE predictions SET live = FALSE, scheduled_at = COALESCE(scheduled_at, expected_at) \
         WHERE live = TRUE AND vehicle_stop_sequence = -1",
    )
    .statement()
    .await?;

    Ok(())
}
