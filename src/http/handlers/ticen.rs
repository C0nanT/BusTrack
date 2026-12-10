use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde::Serialize;

use crate::http::handlers::arrivals::trip_map::{self, ListedDeparture, StopMarker};
use crate::http::handlers::arrivals::{self, Arrival, FRESH_HEADER, MapQuery, SourceFailure, hidden_lines};
use crate::models::Stop;
use crate::services::mobilibus::Mobilibus;

const TICEN: &str = "TICEN";
/// One list for every stop, so it keeps the length of a single stop's list.
const LISTED: usize = 5;
/// The Ivo Silveira stop is the nearer one to TICEN along the route, about a minute quicker from there; its buses
/// rank as if they came this much earlier, and win a tie.
const PREFERRED_CODE: &str = "11172";
const PREFERRED_HEAD_START_MINUTES: i64 = 1;

/// An arrival with the stop it comes to.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StopArrival {
    stop_id: i64,
    stop_name: String,
    #[serde(flatten)]
    arrival: Arrival,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StopFailure {
    stop_name: String,
    #[serde(flatten)]
    failure: SourceFailure,
}

/// The buses to TICEN from every stop heading there, in one list soonest first, so the first row says which stop to
/// walk to.
pub async fn index(
    mobilibus: Inject<Mobilibus>,
    Query(query): Query<MapQuery>,
    request: Request,
) -> laravel::Result<Page> {
    let mobilibus = match request.header(FRESH_HEADER) {
        Some(_) => mobilibus.fresh(),
        None => (*mobilibus).clone(),
    };
    let hidden = hidden_lines::HiddenLines::from_cookie(request.cookie(hidden_lines::COOKIE));
    let now = laravel::now().timestamp();
    Stop::keep_collecting(now).await?;

    let mut listed: Vec<((Timestamp, bool), StopArrival, ListedDeparture)> = Vec::new();
    let mut failures = Vec::new();
    let mut markers = Vec::new();
    let towards_ticen = Stop::query()
        .filter(Stop::destination.eq(TICEN))
        .order_by(Stop::id.asc())
        .get()
        .await?;
    for stop in towards_ticen {
        if let (Some(lat), Some(lng)) = (stop.lat, stop.lng) {
            markers.push(StopMarker { lat, lng });
        }
        let (stop_id, stop_name) = (stop.id, stop.name.clone());
        let preferred = stop.code == PREFERRED_CODE;
        let (board, for_map) = arrivals::board(stop, &mobilibus, &hidden, now).await?;
        failures.extend(board.source_failures.into_iter().map(|failure| StopFailure {
            stop_name: stop_name.clone(),
            failure,
        }));
        listed.extend(board.arrivals.into_iter().zip(for_map).map(|(arrival, departure)| {
            let rank = match preferred {
                true => (arrival.expected_at.minus(PREFERRED_HEAD_START_MINUTES.minutes()), false),
                false => (arrival.expected_at, true),
            };
            let arrival = StopArrival {
                stop_id,
                stop_name: stop_name.clone(),
                arrival,
            };
            (rank, arrival, departure)
        }));
    }
    listed.sort_by_key(|(rank, _, _)| *rank);
    listed.truncate(LISTED);
    let (arrivals, listed_all): (Vec<_>, Vec<_>) = listed
        .into_iter()
        .map(|(_, arrival, departure)| (arrival, departure))
        .unzip();

    let chosen = trip_map::choose(
        listed_all.clone(),
        query.trip.as_deref().map(|trip| (query.network, trip)),
    );

    Ok(inertia::render(
        "Ticen/Index",
        props! {
            arrivals,
            failures,
            map => inertia::lazy(async move || match chosen {
                Some(item) => Ok(Some(
                    trip_map::load(&mobilibus, item, &listed_all, now).await?.with_stops(markers),
                )),
                None => Ok::<_, laravel::Error>(None),
            }),
        },
    ))
}
