use std::collections::BTreeSet;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Network, SIM_PROJECT_ID, Stop};
use crate::services::mobilibus::{FoundStop, Lookup, Mobilibus};

#[laravel::query]
pub struct Search {
    code: Option<String>,
    /// The map tile the stop was picked on, so the lookup finds it beyond the city centre.
    column: Option<u32>,
    row: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Line {
    short_name: String,
    long_name: String,
    headsign: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StopForm {
    id: i64,
    code: String,
    name: String,
    address: String,
    destination: String,
    collecting_until: Option<Timestamp>,
}

impl From<Stop> for StopForm {
    fn from(stop: Stop) -> Self {
        Self {
            id: stop.id,
            code: stop.code,
            name: stop.name,
            address: stop.address,
            destination: stop.destination,
            collecting_until: stop.collecting_until,
        }
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreStop {
    #[validate(required, max_length(20), label = "código")]
    code: String,
    #[validate(required, max_length(255), label = "destino")]
    destination: String,
    column: Option<u32>,
    row: Option<u32>,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateStop {
    #[validate(required, max_length(255), label = "destino")]
    destination: String,
}

pub async fn index() -> laravel::Result<Page> {
    let stops: Vec<StopForm> = Stop::query()
        .order_by(Stop::id.asc())
        .get()
        .await?
        .into_iter()
        .map(StopForm::from)
        .collect();

    Ok(inertia::render("Stops/Index", props! { stops }))
}

pub async fn create(Query(search): Query<Search>, mobilibus: Inject<Mobilibus>) -> laravel::Result<Page> {
    let hint = search.column.zip(search.row);
    let Some(code) = search
        .code
        .map(|code| code.trim().to_owned())
        .filter(|code| !code.is_empty())
    else {
        return Ok(inertia::render(
            "Stops/Create",
            props! { code => "", notFound => false, sourceUnavailable => false },
        ));
    };

    let found = match mobilibus.find_stop(Network::Sim, &code, hint).await? {
        Lookup::Found(found) => found,
        Lookup::NotFound => {
            return Ok(inertia::render(
                "Stops/Create",
                props! { code, notFound => true, sourceUnavailable => false },
            ));
        }
        Lookup::Unavailable => {
            return Ok(inertia::render(
                "Stops/Create",
                props! { code, notFound => false, sourceUnavailable => true },
            ));
        }
    };

    let lines = lines_of(&mobilibus, &found).await?;

    Ok(inertia::render(
        "Stops/Create",
        props! { code, notFound => false, sourceUnavailable => lines.is_none(), stop => found, lines => lines.unwrap_or_default() },
    ))
}

pub async fn store(mobilibus: Inject<Mobilibus>, Valid(form): Valid<StoreStop>) -> laravel::Result<Redirect> {
    let code = form.code.trim().to_owned();

    let found = match mobilibus
        .find_stop(Network::Sim, &code, form.column.zip(form.row))
        .await?
    {
        Lookup::Found(found) => found,
        Lookup::NotFound => invalid!(code => "Ponto não encontrado. Confira o código."),
        Lookup::Unavailable => invalid!(code => "A Mobilibus não respondeu. Tente de novo em instantes."),
    };

    let registered = Stop::query()
        .filter(Stop::project_id.eq(SIM_PROJECT_ID))
        .filter(Stop::source_stop_id.eq(found.stop_id))
        .exists()
        .await?;
    if registered {
        invalid!(code => "Este ponto já está cadastrado.");
    }

    create!(Stop {
        project_id: SIM_PROJECT_ID,
        source_stop_id: found.stop_id,
        code: code,
        name: found.name,
        address: found.address,
        destination: form.destination,
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn edit(stop: Stop) -> Page {
    inertia::render("Stops/Edit", props! { stop => StopForm::from(stop) })
}

pub async fn update(mut stop: Stop, Valid(form): Valid<UpdateStop>) -> laravel::Result<Redirect> {
    update!(stop {
        destination: form.destination,
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn destroy(stop: Stop) -> laravel::Result<Redirect> {
    stop.delete().await?;

    Ok(redirect!(index))
}

/// The distinct lines serving the stop with the destinations they announce, so the user can confirm the side of the street.
/// `None` when the source failed.
async fn lines_of(mobilibus: &Mobilibus, found: &FoundStop) -> laravel::Result<Option<Vec<Line>>> {
    let Some(departures) = mobilibus.preview_departures(Network::Sim, found.stop_id).await? else {
        return Ok(None);
    };

    let distinct: BTreeSet<(String, String, String)> = departures
        .into_iter()
        .map(|departure| {
            (
                departure.route_short_name,
                departure.route_long_name,
                departure.headsign,
            )
        })
        .collect();

    Ok(Some(
        distinct
            .into_iter()
            .map(|(short_name, long_name, headsign)| Line {
                short_name,
                long_name,
                headsign,
            })
            .collect(),
    ))
}

pub mod hidden_routes;
pub mod passages;
pub mod tiles;
