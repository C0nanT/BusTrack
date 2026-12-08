use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Network, SourceRequest, Stop, Trigger};

/// One trip's arrival at a stop as reported by one successful source request.
#[model]
pub struct Prediction {
    pub id: i64,
    pub stop_id: i64,
    pub source_request_id: i64,
    #[default]
    pub network: Network,
    pub trip_feed_id: String,
    pub route_short_name: String,
    /// Timetable time at the stop; the source only reports it while the trip is not live.
    pub scheduled_at: Option<Timestamp>,
    pub expected_at: Timestamp,
    pub live: bool,
    pub vehicle_id: Option<String>,
    pub gps_at: Option<Timestamp>,
    /// Position of the stop along the trip; missing on rows recorded before it was kept.
    pub stop_sequence: Option<i32>,
    pub vehicle_stop_sequence: Option<i32>,
    pub operating_on: Option<Date>,
    pub observed_at: Timestamp,
    pub trigger: Trigger,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub stop: BelongsTo<Stop>,
    #[belongs_to]
    pub source_request: BelongsTo<SourceRequest>,
}

#[factory(Prediction)]
pub struct PredictionFactory;

impl PredictionFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Prediction> {
        let now = laravel::now().timestamp();
        create!(Prediction {
            stop: Stop::factory(),
            source_request: SourceRequest::factory(),
            trip_feed_id: "3172899S700449P091700",
            route_short_name: "670",
            scheduled_at: Some(now),
            expected_at: now,
            live: false,
            vehicle_id: None::<String>,
            gps_at: None::<Timestamp>,
            observed_at: now,
            trigger: Trigger::Automatic,
        })
    }
}
