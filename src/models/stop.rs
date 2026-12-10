use laravel::db::Json;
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
    /// More SIM headsigns followed besides `destination`.
    #[default]
    pub other_destinations: Json<Vec<String>>,
    /// Empty for stops registered before the position was kept.
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    /// The metropolitan stop at the same place; without it the stop is SIM only.
    pub metropolitan_stop_id: Option<i64>,
    /// Most metropolitan stops have no public code.
    pub metropolitan_code: Option<String>,
    pub metropolitan_name: Option<String>,
    /// Metropolitan headsigns are long, so they only need to contain this.
    pub metropolitan_destination: Option<String>,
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

    /// The networks queried for this stop: the SIM always, the metropolitan one when linked.
    pub fn networks(&self) -> Vec<Network> {
        let mut networks = vec![self.network()];
        if self.metropolitan_stop_id.is_some() {
            networks.push(Network::Metropolitan);
        }
        networks
    }

    /// The id the source knows this stop by in `network`; `None` when it has no stop there.
    pub fn source_stop_id_on(&self, network: Network) -> Option<i64> {
        match network {
            Network::Sim => Some(self.source_stop_id),
            Network::Metropolitan => self.metropolitan_stop_id,
        }
    }

    /// The SIM wants one of the exact destinations; metropolitan headsigns only have to contain theirs.
    pub fn heads_to(&self, network: Network, headsign: &str) -> bool {
        match network {
            Network::Sim => self
                .destinations()
                .any(|destination| normalize(headsign) == normalize(destination)),
            Network::Metropolitan => {
                normalize(headsign).contains(&normalize(self.metropolitan_destination.as_deref().unwrap_or_default()))
            }
        }
    }

    /// The SIM headsigns this stop follows, the main destination first.
    pub fn destinations(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.destination).chain(self.other_destinations.iter())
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
