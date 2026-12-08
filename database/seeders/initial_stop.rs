use laravel::db::seeder;
use laravel::model::create;

use crate::models::{SIM_PROJECT_ID, Stop};

#[seeder]
pub async fn initial_stop() -> laravel::Result<()> {
    Stop::first_or_create(
        Stop::project_id.eq(SIM_PROJECT_ID) & Stop::source_stop_id.eq(920652),
        create!(Stop {
            code: "11172",
            name: "Avenida Governador Ivo Silveira",
            address: "Av. Gov. Ivo Silveira, 4276–4326",
            destination: "TICEN",
            ..
        }),
    )
    .await?;

    Ok(())
}
