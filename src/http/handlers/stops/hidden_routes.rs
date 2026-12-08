use laravel::model::create;
use laravel::prelude::*;

use crate::models::{HiddenRoute, Stop};

#[laravel::input(fills = HiddenRoute)]
#[validate(anyone)]
pub struct StoreHiddenRoute {
    #[validate(required, max_length(32))]
    route_short_name: String,
}

pub async fn store(stop: Stop, Valid(form): Valid<StoreHiddenRoute>) -> laravel::Result<Redirect> {
    HiddenRoute::first_or_create(
        HiddenRoute::stop_id.eq(stop.id)
            & HiddenRoute::network.eq(stop.network())
            & HiddenRoute::route_short_name.eq(form.route_short_name.clone()),
        create!(HiddenRoute {
            stop_id: stop.id,
            network: stop.network(),
            ..form
        }),
    )
    .await?;

    Ok(Redirect::back())
}

pub async fn destroy(stop: Stop, hidden_route: HiddenRoute) -> laravel::Result<Redirect> {
    if hidden_route.stop_id != stop.id {
        return Err(laravel::abort(404));
    }

    hidden_route.delete().await?;

    Ok(Redirect::back())
}
