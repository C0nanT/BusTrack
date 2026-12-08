use laravel::time::ToSpan;
use laravel::time::civil::Date;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde::Serialize;

use crate::models::Network;
use crate::services::mobilibus::TIMEZONE;

/// The period ends today and starts this many days earlier: four whole weeks.
const DEFAULT_PERIOD_DAYS: i32 = 27;

/// The longest period a request may ask for, so the whole history is never loaded at once.
const MAX_PERIOD_DAYS: i32 = 366;

/// `to` may not come before `from` nor run more than `MAX_PERIOD_DAYS` past it.
/// The query is lenient, so a rejected `to` is dropped and falls back to today.
struct EndsWithinPeriod;

impl ValidationRule for EndsWithinPeriod {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let from = field
            .get("from")
            .and_then(|value| value.as_str())
            .and_then(|text| text.parse::<Date>().ok());
        let to = field
            .value
            .and_then(|value| value.as_str())
            .and_then(|text| text.parse::<Date>().ok());
        let (Some(from), Some(to)) = (from, to) else {
            return Ok(());
        };

        if to < from {
            return Err(field.reject("O :attribute não pode ser antes do início."));
        }
        match from.checked_add(MAX_PERIOD_DAYS.days()) {
            Ok(limit) if to > limit => Err(field.reject("O período pode ter no máximo 366 dias.")),
            _ => Ok(()),
        }
    }
}

#[laravel::query]
pub struct Filters {
    stop: Option<i64>,
    route: Option<String>,
    network: Option<Network>,
    from: Option<Date>,
    #[validate(EndsWithinPeriod, label = "fim")]
    to: Option<Date>,
}

/// The filters in force once the defaults are filled in.
#[derive(Serialize)]
pub struct Applied {
    pub stop: Option<i64>,
    pub route: Option<String>,
    /// The network of `route`: a number alone never tells the two networks apart.
    pub network: Network,
    pub from: Date,
    pub to: Date,
}

impl Filters {
    /// Defaults to the first of `stop_ids`, every route and the four weeks ending today.
    pub fn apply(self, stop_ids: &[i64]) -> laravel::Result<Applied> {
        let to = match self.to {
            Some(to) => to,
            None => laravel::now().in_tz(TIMEZONE)?.date(),
        };
        let from = match self.from {
            Some(from) => from,
            None => to.checked_sub(DEFAULT_PERIOD_DAYS.days())?,
        };

        Ok(Applied {
            stop: self.stop.or_else(|| stop_ids.first().copied()),
            route: self.route.filter(|route| !route.is_empty()),
            network: self.network.unwrap_or_default(),
            from,
            to,
        })
    }
}
