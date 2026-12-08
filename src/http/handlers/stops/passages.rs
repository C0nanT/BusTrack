use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Network, Passage, PassageStatus, Prediction, Stop, TripRef};

#[laravel::input]
#[validate(anyone)]
pub struct StorePassage {
    #[validate(required, max_length(255), label = "viagem")]
    trip_feed_id: String,
    #[serde(default)]
    network: Network,
}

/// "Passou agora": the bus of this trip went by the stop right now.
pub async fn store(stop: Stop, Valid(form): Valid<StorePassage>) -> laravel::Result<Redirect> {
    let of_trip = || {
        Prediction::query()
            .filter(Prediction::stop_id.eq(stop.id))
            .filter(Prediction::network.eq(form.network))
            .filter(Prediction::trip_feed_id.eq(form.trip_feed_id.as_str()))
            .filter(Prediction::operating_on.is_not_null())
            .order_by(Prediction::observed_at.desc())
    };
    let Some(latest) = of_trip().first().await? else {
        return Err(laravel::abort(404));
    };
    let Some(operating_on) = latest.operating_on else {
        return Err(laravel::abort(404));
    };
    let timetabled = of_trip()
        .filter(Prediction::operating_on.eq(operating_on))
        .filter(Prediction::scheduled_at.is_not_null())
        .first()
        .await?;

    let trip = TripRef {
        network: latest.network,
        trip_feed_id: form.trip_feed_id,
        route_short_name: latest.route_short_name,
        operating_on,
        scheduled_at: timetabled.and_then(|prediction| prediction.scheduled_at),
    };
    let passed_at: Option<Timestamp> = Some(laravel::now().timestamp());
    Passage::record_manual(&stop, trip, PassageStatus::Passed, passed_at).await?;

    Ok(Redirect::back())
}
