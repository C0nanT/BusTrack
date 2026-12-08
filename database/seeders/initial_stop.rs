use laravel::db::seeder;
use laravel::model::{create, update};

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
            lat: Some(-27.598409),
            lng: Some(-48.578141),
            ..
        }),
    )
    .await?;

    Ok(())
}

/// Pairs the initial stop with the metropolitan stop at the same place.
#[seeder]
pub async fn metropolitan_link() -> laravel::Result<()> {
    let Some(mut stop) = Stop::query()
        .filter(Stop::project_id.eq(SIM_PROJECT_ID) & Stop::source_stop_id.eq(920652))
        .first()
        .await?
    else {
        return Ok(());
    };

    update!(stop {
        metropolitan_stop_id: Some(28455621),
        metropolitan_code: Some("237".to_owned()),
        metropolitan_name: Some("Avenida Governador Ivo Silveira, 4276-4326".to_owned()),
        metropolitan_destination: Some("Florianópolis".to_owned()),
    })
    .await?;

    Ok(())
}
