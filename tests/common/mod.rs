// Each test crate compiles this module on its own and uses only some of the helpers.
#![allow(dead_code)]

use laravel::time::ZonedDateTime;
use serde_json::Value;

/// A local wall-clock time such as `2026-12-08T11:05:00` in São Paulo.
pub fn sao_paulo(datetime: &str) -> ZonedDateTime {
    format!("{datetime}-03:00[America/Sao_Paulo]").parse().unwrap()
}

pub fn fixture(json: &str) -> Value {
    serde_json::from_str(json).unwrap()
}

/// The real departures board of the initial stop, captured on Monday 2026-12-07.
pub fn departures_920652() -> Value {
    fixture(include_str!("../fixtures/departures_332_920652.json"))
}
