// Each test crate compiles this module on its own and uses only some of the helpers.
#![allow(dead_code)]

use laravel::time::ZonedDateTime;
use serde_json::{Value, json};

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

/// The real metropolitan board of stop 237 (stopId 28455621), captured on Tuesday 2026-12-08 at 16h51.
pub fn departures_625_28455621() -> Value {
    fixture(include_str!("../fixtures/departures_625_28455621.json"))
}

/// The real trip details of the 670 Monte Cristo trip, captured on Tuesday 2026-12-08.
pub fn trip_details_3172899() -> Value {
    fixture(include_str!("../fixtures/trip_details_332_3172899.json"))
}

/// The real trip details of the 0355 metropolitan trip to Florianópolis, captured on Tuesday 2026-12-08, with no bus listed.
pub fn trip_details_625_4714394() -> Value {
    fixture(include_str!("../fixtures/trip_details_625_4714394.json"))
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

/// A departures board of one 670 Monte Cristo trip with the given departures.
pub fn board(departures: Vec<Value>) -> Value {
    json!({
        "stopName": "Avenida Governador Ivo Silveira ",
        "time": 0,
        "tzOffset": -3,
        "trips": [{
            "tripId": 3172899,
            "headsign": "TICEN",
            "directionId": 0,
            "routeId": 1,
            "shortName": "670",
            "longName": "Monte Cristo",
            "color": "#27ae60",
            "ac": false,
            "stopSequence": 22,
            "departures": departures,
        }],
        "alerts": [],
    })
}

/// A departure of bus 23340, which has reached `vehicle_stop_sequence` along the trip.
pub fn live(trip: &str, time: &str, next_day: bool, gps_time: &str, vehicle_stop_sequence: i32) -> Value {
    json!({
        "tripFeedId": trip,
        "time": time,
        "nextDay": next_day,
        "wa": false,
        "extra": false,
        "positionAge": 10,
        "vehicleId": "23340",
        "gpsTime": gps_time,
        "bearing": 89,
        "stopSequence": vehicle_stop_sequence,
        "delay": 0,
    })
}

/// A departure whose bus is assigned but has not started the trip.
pub fn assigned(trip: &str, time: &str, vehicle_id: &str) -> Value {
    json!({
        "tripFeedId": trip,
        "time": time,
        "nextDay": false,
        "wa": false,
        "extra": false,
        "vehicleId": vehicle_id,
        "gpsTime": "09:34:44",
        "bearing": 89,
        "stopSequence": -1,
        "delay": 0,
    })
}

pub fn scheduled(trip: &str, time: &str) -> Value {
    json!({ "tripFeedId": trip, "time": time, "nextDay": false, "wa": true, "extra": false })
}
