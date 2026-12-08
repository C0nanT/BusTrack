mod inspire;

use laravel::schedule::{self, Schedule};

use crate::models::{Passage, Stop, Trigger};
use crate::services::mobilibus::Mobilibus;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .call(collect_departures)
        .name("collect-departures")
        .every_minute();
}

/// Fetches departures for every stop still collecting after the last visit to the arrivals page.
pub async fn collect_departures() -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    let mobilibus = laravel::resolve::<Mobilibus>().await?;

    for stop in Stop::query().order_by(Stop::id.asc()).get().await? {
        if !stop.collects_at(now) {
            continue;
        }
        for network in stop.networks() {
            if let Err(error) = mobilibus.departures(&stop, network, Trigger::Automatic).await {
                tracing::error!(stop_id = stop.id, ?network, %error, "collecting departures failed");
            }
        }
        if let Err(error) = Passage::detect(&stop).await {
            tracing::error!(stop_id = stop.id, %error, "detecting passages failed");
        }
    }

    Ok(())
}
