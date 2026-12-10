use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::arrivals::trip_map::{self, ListedDeparture, StopMarker};
use crate::http::handlers::arrivals::{self, Arrival, FRESH_HEADER, MapQuery, SourceFailure, hidden_lines};
use crate::models::Stop;
use crate::services::mobilibus::Mobilibus;

const TICEN: &str = "TICEN";
/// One list for every stop, so it keeps the length of a single stop's list.
const LISTED: usize = 5;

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

    let mut listed: Vec<(StopArrival, ListedDeparture)> = Vec::new();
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
        let (board, for_map) = arrivals::board(stop, &mobilibus, &hidden, now).await?;
        failures.extend(board.source_failures.into_iter().map(|failure| StopFailure {
            stop_name: stop_name.clone(),
            failure,
        }));
        listed.extend(board.arrivals.into_iter().zip(for_map).map(|(arrival, departure)| {
            let arrival = StopArrival {
                stop_id,
                stop_name: stop_name.clone(),
                arrival,
            };
            (arrival, departure)
        }));
    }
    listed.sort_by_key(|(item, _)| item.arrival.expected_at);
    listed.truncate(LISTED);
    let (arrivals, listed_all): (Vec<_>, Vec<_>) = listed.into_iter().unzip();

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
