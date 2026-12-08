use std::collections::BTreeSet;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Network, SIM_PROJECT_ID, Stop};
use crate::services::mobilibus::{Lookup, Mobilibus};

/// How far from the SIM stop a metropolitan stop may stand to be suggested for it.
const NEARBY_METRES: f64 = 150.0;

#[laravel::query]
pub struct Search {
    code: Option<String>,
    /// The map tile the stop was picked on, so the lookup finds it beyond the city centre.
    column: Option<u32>,
    row: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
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
    lat: Option<f64>,
    lng: Option<f64>,
    metropolitan_stop_id: Option<i64>,
    metropolitan_code: Option<String>,
    metropolitan_name: Option<String>,
    metropolitan_destination: Option<String>,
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
            lat: stop.lat,
            lng: stop.lng,
            metropolitan_stop_id: stop.metropolitan_stop_id,
            metropolitan_code: stop.metropolitan_code,
            metropolitan_name: stop.metropolitan_name,
            metropolitan_destination: stop.metropolitan_destination,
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
    metropolitan_stop_id: Option<i64>,
    #[validate(max_length(255), label = "destino metropolitano")]
    metropolitan_destination: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateStop {
    #[validate(required, max_length(255), label = "destino")]
    destination: String,
    metropolitan_stop_id: Option<i64>,
    #[validate(max_length(255), label = "destino metropolitano")]
    metropolitan_destination: Option<String>,
}

/// The metropolitan stop a stop is paired with, as saved on it.
struct Link {
    stop_id: i64,
    code: Option<String>,
    name: String,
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

    let lines = lines_of(&mobilibus, Network::Sim, found.stop_id).await?;

    Ok(inertia::render(
        "Stops/Create",
        props! { code, notFound => false, sourceUnavailable => lines.is_none(), stop => found, lines => lines.unwrap_or_default(), nearbyMetres => NEARBY_METRES },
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

    let link = linked(
        &mobilibus,
        Some((found.lat, found.lng)),
        None,
        form.metropolitan_stop_id,
        form.metropolitan_destination,
    )
    .await?;

    create!(Stop {
        project_id: SIM_PROJECT_ID,
        source_stop_id: found.stop_id,
        code: code,
        name: found.name,
        address: found.address,
        destination: form.destination,
        lat: Some(found.lat),
        lng: Some(found.lng),
        metropolitan_stop_id: link.as_ref().map(|link| link.stop_id),
        metropolitan_code: link.as_ref().and_then(|link| link.code.clone()),
        metropolitan_name: link.as_ref().map(|link| link.name.clone()),
        metropolitan_destination: link.map(|link| link.destination),
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn edit(mut stop: Stop, mobilibus: Inject<Mobilibus>) -> laravel::Result<Page> {
    // Only for suggesting nearby stops; saving the stop is what keeps the position.
    if let Some((lat, lng)) = position_of(&stop, &mobilibus).await? {
        stop.lat = Some(lat);
        stop.lng = Some(lng);
    }

    Ok(inertia::render(
        "Stops/Edit",
        props! { stop => StopForm::from(stop), nearbyMetres => NEARBY_METRES },
    ))
}

pub async fn update(
    mut stop: Stop,
    mobilibus: Inject<Mobilibus>,
    Valid(form): Valid<UpdateStop>,
) -> laravel::Result<Redirect> {
    let position = position_of(&stop, &mobilibus).await?;
    let link = linked(
        &mobilibus,
        position,
        Some(&stop),
        form.metropolitan_stop_id,
        form.metropolitan_destination,
    )
    .await?;

    update!(stop {
        destination: form.destination,
        lat: position.map(|(lat, _)| lat),
        lng: position.map(|(_, lng)| lng),
        metropolitan_stop_id: link.as_ref().map(|link| link.stop_id),
        metropolitan_code: link.as_ref().and_then(|link| link.code.clone()),
        metropolitan_name: link.as_ref().map(|link| link.name.clone()),
        metropolitan_destination: link.map(|link| link.destination),
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn destroy(stop: Stop) -> laravel::Result<Redirect> {
    stop.delete().await?;

    Ok(redirect!(index))
}

/// The position of a stop; a stop that predates storing it is found by its code.
async fn position_of(stop: &Stop, mobilibus: &Mobilibus) -> laravel::Result<Option<(f64, f64)>> {
    if let Some(position) = stop.lat.zip(stop.lng) {
        return Ok(Some(position));
    }

    Ok(match mobilibus.find_stop(Network::Sim, &stop.code, None).await? {
        Lookup::Found(found) => Some((found.lat, found.lng)),
        _ => None,
    })
}

/// The metropolitan stop chosen in the form, which must stand near the stop and come with its destination.
/// `None` when the form unlinks the stop. A stop kept on the metropolitan stop it already has needs no lookup.
async fn linked(
    mobilibus: &Mobilibus,
    position: Option<(f64, f64)>,
    current: Option<&Stop>,
    chosen: Option<i64>,
    destination: Option<String>,
) -> laravel::Result<Option<Link>> {
    let Some(stop_id) = chosen else {
        return Ok(None);
    };
    let destination = destination
        .map(|destination| destination.trim().to_owned())
        .unwrap_or_default();
    if destination.is_empty() {
        invalid!(metropolitan_destination => "Informe o destino metropolitano.");
    }

    if let Some(current) = current.filter(|current| current.metropolitan_stop_id == Some(stop_id)) {
        return Ok(Some(Link {
            stop_id,
            code: current.metropolitan_code.clone(),
            name: current.metropolitan_name.clone().unwrap_or_default(),
            destination,
        }));
    }

    let Some(position) = position else {
        invalid!(metropolitan_stop_id => "Não foi possível localizar este ponto para vincular.");
    };
    let Some(nearby) = mobilibus
        .stops_near(Network::Metropolitan, position, NEARBY_METRES)
        .await?
    else {
        invalid!(metropolitan_stop_id => "A Mobilibus não respondeu. Tente de novo em instantes.");
    };
    let Some(found) = nearby.into_iter().find(|nearby| nearby.stop.stop_id == stop_id) else {
        invalid!(metropolitan_stop_id => "Este ponto metropolitano não fica perto do ponto.");
    };

    Ok(Some(Link {
        stop_id,
        code: found.stop.code,
        name: found.stop.name,
        destination,
    }))
}

/// The distinct lines serving the stop with the destinations they announce, so the user can confirm the side of the street.
/// `None` when the source failed.
async fn lines_of(mobilibus: &Mobilibus, network: Network, source_stop_id: i64) -> laravel::Result<Option<Vec<Line>>> {
    let Some(departures) = mobilibus.preview_departures(network, source_stop_id).await? else {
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
pub mod metropolitan_stops;
pub mod passages;
pub mod tiles;
