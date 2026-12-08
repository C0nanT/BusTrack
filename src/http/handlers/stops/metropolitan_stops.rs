use laravel::prelude::*;

use super::{Line, NEARBY_METRES, lines_of};
use crate::models::Network;
use crate::services::mobilibus::{self, Mobilibus, NearbyStop};

#[laravel::query]
pub struct Near {
    lat: f64,
    lng: f64,
}

/// The metropolitan stops standing near a position, nearest first, to pair with a SIM stop.
pub async fn index(Query(near): Query<Near>, mobilibus: Inject<Mobilibus>) -> laravel::Result<Json<Vec<NearbyStop>>> {
    let position = (near.lat, near.lng);
    if !mobilibus::tiles_around(position, NEARBY_METRES)
        .into_iter()
        .all(mobilibus::in_city)
    {
        return Err(laravel::abort(404));
    }

    let stops = mobilibus
        .stops_near(Network::Metropolitan, position, NEARBY_METRES)
        .await?
        .ok_or_else(|| laravel::abort(503))?;

    Ok(Json(stops))
}

/// The lines of a metropolitan stop, to confirm it is the right one.
pub async fn show(Params(stop_id): Params<i64>, mobilibus: Inject<Mobilibus>) -> laravel::Result<Json<Vec<Line>>> {
    let lines = lines_of(&mobilibus, Network::Metropolitan, stop_id)
        .await?
        .ok_or_else(|| laravel::abort(503))?;

    Ok(Json(lines))
}
