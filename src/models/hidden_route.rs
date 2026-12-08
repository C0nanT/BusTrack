use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::Network;

/// A bus line the user hid from one stop's arrival list.
#[model]
pub struct HiddenRoute {
    pub id: i64,
    pub stop_id: i64,
    #[default]
    pub network: Network,
    pub route_short_name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
