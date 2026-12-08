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

/// The real trip details of the 670 Monte Cristo trip, captured on Tuesday 2026-12-08.
pub fn trip_details_3172899() -> Value {
    fixture(include_str!("../fixtures/trip_details_332_3172899.json"))
}

/// How many calls went to the departures endpoint, whatever else the page asked the source.
pub fn departures_calls(http: &laravel::http::client::HttpFake) -> usize {
    http.sent()
        .iter()
        .filter(|request| request.url().contains("mobilibus.com/api/departures"))
        .count()
}

/// A fake source answering the departures board and the trip details with the captured fixtures.
pub fn fake_source() -> laravel::http::client::HttpFake {
    laravel::http::client::fake()
        .with("mobilibus.com/api/departures*", departures_920652())
        .with("mobilibus.com/api/trip-details*", trip_details_3172899())
}
