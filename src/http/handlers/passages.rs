use laravel::inertia::{self, Page, props};
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::time::tz::TimeZone;
use serde::Serialize;

use crate::models::{Network, Passage, PassageOrigin, PassageStatus};
use crate::services::mobilibus::TIMEZONE;

const PER_PAGE: u64 = 25;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ManualPassage {
    id: i64,
    network: Network,
    stop_name: String,
    route_short_name: String,
    operating_on: Date,
    scheduled_time: Option<String>,
    status: PassageStatus,
    passed_time: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let zone = TimeZone::get(TIMEZONE)?;
    let passages = Passage::query()
        .with(Passage::stop)
        .filter(Passage::origin.eq(PassageOrigin::Manual))
        .order_by(Passage::operating_on.desc())
        .order_by(Passage::id.desc())
        .paginate(PER_PAGE)
        .await?
        .map(|passage| ManualPassage {
            id: passage.id,
            network: passage.network,
            stop_name: passage.stop.name.clone(),
            route_short_name: passage.route_short_name,
            operating_on: passage.operating_on,
            scheduled_time: local_time(passage.scheduled_at, &zone),
            status: passage.status,
            passed_time: local_time(passage.passed_at, &zone),
        });

    Ok(inertia::render("Passages/Index", props! { passages }))
}

fn local_time(at: Option<Timestamp>, zone: &TimeZone) -> Option<String> {
    at.map(|at| at.to_zoned_datetime(zone.clone()).strftime("%H:%M").to_string())
}
