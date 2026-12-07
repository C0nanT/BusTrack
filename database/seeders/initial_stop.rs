use laravel::db::seeder;
use laravel::model::create;
use laravel::time::civil;

use crate::models::{SIM_PROJECT_ID, Stop, weekdays};

#[seeder]
pub async fn initial_stop() -> laravel::Result<()> {
    Stop::first_or_create(
        Stop::project_id.eq(SIM_PROJECT_ID) & Stop::source_stop_id.eq(920652),
        create!(Stop {
            code: "11172",
            name: "Avenida Governador Ivo Silveira",
            address: "Av. Gov. Ivo Silveira, 4276–4326",
            destination: "TICEN",
            collection_weekdays: weekdays(),
            collection_starts_at: civil::time(11, 0, 0, 0),
            collection_ends_at: civil::time(12, 0, 0, 0),
            ..
        }),
    )
    .await?;

    Ok(())
}
