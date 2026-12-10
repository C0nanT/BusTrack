use laravel::db::{Json, seeder};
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

/// The stop across the avenue from the initial one, followed only for the buses that reach the transfer at stop 11173
/// or, for the 672, at stop 11171.
#[seeder]
pub async fn monte_cristo_stop() -> laravel::Result<()> {
    let other_destinations = Json(vec!["Monte Cristo via Esc. Edith Gama Ramos".to_owned()]);

    Stop::update_or_create(
        Stop::project_id.eq(SIM_PROJECT_ID) & Stop::source_stop_id.eq(920651),
        create!(Stop {
            code: "11161",
            name: "Avenida Governador Ivo Silveira",
            address: "Av. Gov. Ivo Silveira, 1264",
            destination: "Monte Cristo",
            other_destinations,
            lat: Some(-27.598635),
            lng: Some(-48.578787),
            ..
        }),
    )
    .await?;

    Ok(())
}

/// The stop on Rua Santos Saraiva served by the 631 towards TICEN. The metropolitan stop at the same place is left
/// unlinked: only the 631 is followed there.
#[seeder]
pub async fn santos_saraiva_stop() -> laravel::Result<()> {
    Stop::update_or_create(
        Stop::project_id.eq(SIM_PROJECT_ID) & Stop::source_stop_id.eq(920737),
        create!(Stop {
            code: "11242",
            name: "Rua Santos Saraiva",
            address: "Rua Santos Saraiva, 1051–1119",
            destination: "TICEN",
            lat: Some(-27.596077),
            lng: Some(-48.582953),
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
