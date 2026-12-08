use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Network, Stop};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Success,
    Failure,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FailureReason {
    Timeout,
    Http,
    UnexpectedFormat,
    Connection,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    Adhoc,
    Automatic,
}

/// One call to the data source. Lookups made while registering a stop have no stop yet.
#[model]
pub struct SourceRequest {
    pub id: i64,
    pub stop_id: Option<i64>,
    #[default]
    pub network: Network,
    pub endpoint: String,
    pub started_at: Timestamp,
    pub duration_ms: i64,
    pub outcome: Outcome,
    pub failure_reason: Option<FailureReason>,
    pub http_status: Option<i32>,
    pub trigger: Trigger,
    pub trips_count: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub stop: BelongsTo<Option<Stop>>,
}

impl SourceRequest {
    pub async fn latest_for(stop: &Stop, network: Network) -> laravel::Result<Option<SourceRequest>> {
        SourceRequest::query()
            .filter(SourceRequest::stop_id.eq(stop.id))
            .filter(SourceRequest::network.eq(network))
            .order_by(SourceRequest::started_at.desc())
            .first()
            .await
    }

    pub async fn latest_success_for(stop: &Stop, network: Network) -> laravel::Result<Option<SourceRequest>> {
        SourceRequest::query()
            .filter(SourceRequest::stop_id.eq(stop.id))
            .filter(SourceRequest::network.eq(network))
            .filter(SourceRequest::outcome.eq(Outcome::Success))
            .order_by(SourceRequest::started_at.desc())
            .first()
            .await
    }
}

#[factory(SourceRequest)]
pub struct SourceRequestFactory;

impl SourceRequestFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<SourceRequest> {
        create!(SourceRequest {
            stop: Stop::factory(),
            endpoint: "https://mobilibus.com/api/departures",
            started_at: laravel::now(),
            duration_ms: 120,
            outcome: Outcome::Success,
            failure_reason: None::<FailureReason>,
            http_status: None::<i32>,
            trigger: Trigger::Adhoc,
            trips_count: Some(10),
        })
    }
}
