use laravel::db::Json;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str::Str;
use laravel::time::civil::{self, Date, Time};
use laravel::time::{Timestamp, ZonedDateTime};

use crate::services::mobilibus::TIMEZONE;

pub const SIM_PROJECT_ID: i32 = 332;

#[model]
pub struct Stop {
    pub id: i64,
    pub project_id: i32,
    pub source_stop_id: i64,
    pub code: String,
    pub name: String,
    pub address: String,
    pub destination: String,
    /// ISO weekday numbers, Monday = 1 through Sunday = 7.
    pub collection_weekdays: Json<Vec<i8>>,
    pub collection_starts_at: Time,
    pub collection_ends_at: Time,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Stop {
    pub fn heads_to(&self, headsign: &str) -> bool {
        normalize(headsign) == normalize(&self.destination)
    }

    /// Whether automatic collection runs at this local time; the window ends before `collection_ends_at`.
    pub fn collects_at(&self, local: &ZonedDateTime) -> bool {
        let time = local.time();
        self.collects_on(local.date()) && time >= self.collection_starts_at && time < self.collection_ends_at
    }

    pub fn collects_on(&self, day: Date) -> bool {
        self.collection_weekdays.contains(&day.weekday().to_monday_one_offset())
    }

    /// When the collection window of `day` closes, or `None` if the stop does not collect that day.
    pub fn window_end_on(&self, day: Date) -> laravel::Result<Option<Timestamp>> {
        if !self.collects_on(day) {
            return Ok(None);
        }

        Ok(Some(
            day.to_datetime(self.collection_ends_at).in_tz(TIMEZONE)?.timestamp(),
        ))
    }
}

fn normalize(text: &str) -> String {
    text.ascii().trim().to_lowercase()
}

pub fn weekdays() -> Json<Vec<i8>> {
    Json(vec![1, 2, 3, 4, 5])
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
            collection_weekdays: weekdays(),
            collection_starts_at: civil::time(11, 0, 0, 0),
            collection_ends_at: civil::time(12, 0, 0, 0),
        })
    }
}
