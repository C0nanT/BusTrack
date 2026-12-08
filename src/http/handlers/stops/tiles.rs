use laravel::prelude::*;

use crate::models::SIM_PROJECT_ID;
use crate::services::mobilibus::{self, FoundStop, Mobilibus};

/// The stops on one map tile, for picking a stop on the map.
pub async fn show(
    Params((column, row)): Params<(u32, u32)>,
    mobilibus: Inject<Mobilibus>,
) -> laravel::Result<Json<Vec<FoundStop>>> {
    if !mobilibus::in_city((column, row)) {
        return Err(laravel::abort(404));
    }

    let stops = mobilibus
        .tile_stops(SIM_PROJECT_ID, column, row)
        .await?
        .ok_or_else(|| laravel::abort(503))?;

    Ok(Json(stops))
}
