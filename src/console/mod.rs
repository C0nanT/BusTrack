mod inspire;

use laravel::schedule::{self, Schedule};

use crate::models::{Passage, Stop, Trigger};
use crate::services::mobilibus::{Mobilibus, TIMEZONE};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .call(collect_departures)
        .name("collect-departures")
        .every_minute();
}

/// Fetches departures for every stop whose collection window is open right now.
pub async fn collect_departures() -> laravel::Result<()> {
    let local = laravel::now().in_tz(TIMEZONE)?;
    let mobilibus = laravel::resolve::<Mobilibus>().await?;

    for stop in Stop::query().order_by(Stop::id.asc()).get().await? {
        if !stop.collects_at(&local) {
            continue;
        }
        if let Err(error) = mobilibus.departures(&stop, Trigger::Automatic).await {
            tracing::error!(stop_id = stop.id, %error, "collecting departures failed");
        }
        if let Err(error) = Passage::detect(&stop).await {
            tracing::error!(stop_id = stop.id, %error, "detecting passages failed");
        }
    }

    Ok(())
}
