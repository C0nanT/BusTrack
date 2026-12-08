use laravel::model::{Faker, IntoCreate, create, factory, model, update};
use laravel::str::Str;
use laravel::time::{Dates, Timestamp, ToSpan};

use crate::models::{Network, SIM_PROJECT_ID};

/// How long automatic collection keeps running after the last visit to the arrivals page.
pub const COLLECTION_MINUTES: i64 = 30;

#[model]
pub struct Stop {
    pub id: i64,
    pub project_id: i32,
    pub source_stop_id: i64,
    pub code: String,
    pub name: String,
    pub address: String,
    pub destination: String,
    /// Automatic collection runs until this moment; empty before the first visit.
    pub collecting_until: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Stop {
    /// Stops are only ever registered from the SIM.
    pub fn network(&self) -> Network {
        Network::of_project(self.project_id).unwrap_or_default()
    }

    pub fn heads_to(&self, headsign: &str) -> bool {
        normalize(headsign) == normalize(&self.destination)
    }

    /// Whether automatic collection runs at `now`; it stops at `collecting_until`.
    pub fn collects_at(&self, now: Timestamp) -> bool {
        self.collecting_until.is_some_and(|until| now < until)
    }

    /// Keeps every stop collecting until `COLLECTION_MINUTES` after `now`.
    pub async fn keep_collecting(now: Timestamp) -> laravel::Result<()> {
        update!(Stop::query() {
            collecting_until: Some(now.plus(COLLECTION_MINUTES.minutes())),
        })
        .await?;

        Ok(())
    }
}

fn normalize(text: &str) -> String {
    text.ascii().trim().to_lowercase()
}

#[factory(Stop)]
pub struct StopFactory;

impl StopFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Stop> {
        create!(Stop {
            project_id: SIM_PROJECT_ID,
            source_stop_id: fake.unique().number(100_000..=999_999i64),
            code: fake.unique().number(10_000..=99_999).to_string(),
            name: fake.street_address(),
            address: fake.street_address(),
            destination: "TICEN",
        })
    }
}
