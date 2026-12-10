use serde::Serialize;

use crate::models::Network;

/// The lines a visitor hid, kept in their own browser so the page never writes what visitors choose.
/// Entries read `stop:network:route` and are separated by commas; the route `*` hides the whole network.
pub const COOKIE: &str = "hidden_lines";

/// The cookie is written by the visitor's browser, so a tampered one is cut short rather than trusted.
const MAX_ENTRIES: usize = 200;
const WHOLE_NETWORK: &str = "*";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HiddenLine {
    pub network: Network,
    pub route_short_name: String,
}

struct Entry {
    stop_id: i64,
    network: Network,
    route: String,
}

pub struct HiddenLines(Vec<Entry>);

impl HiddenLines {
    pub fn from_cookie(value: Option<String>) -> Self {
        let entries = value
            .unwrap_or_default()
            .split(',')
            .take(MAX_ENTRIES)
            .filter_map(|entry| {
                let mut parts = entry.splitn(3, ':');
                let stop_id = parts.next()?.parse().ok()?;
                let network = match parts.next()? {
                    "sim" => Network::Sim,
                    "metropolitan" => Network::Metropolitan,
                    _ => return None,
                };
                let route = parts.next().filter(|route| !route.is_empty() && route.len() <= 32)?;

                Some(Entry {
                    stop_id,
                    network,
                    route: route.to_owned(),
                })
            })
            .collect();

        Self(entries)
    }

    pub fn hides_network(&self, stop_id: i64, network: Network) -> bool {
        self.hides(stop_id, network, WHOLE_NETWORK)
    }

    pub fn hides(&self, stop_id: i64, network: Network, route: &str) -> bool {
        self.0
            .iter()
            .any(|entry| entry.stop_id == stop_id && entry.network == network && entry.route == route)
    }

    /// The single lines hidden at a stop, so the page can offer to show them again.
    pub fn routes_of(&self, stop_id: i64) -> Vec<HiddenLine> {
        let mut routes: Vec<HiddenLine> = self
            .0
            .iter()
            .filter(|entry| entry.stop_id == stop_id && entry.route != WHOLE_NETWORK)
            .map(|entry| HiddenLine {
                network: entry.network,
                route_short_name: entry.route.clone(),
            })
            .collect();
        routes.sort_by(|a, b| a.route_short_name.cmp(&b.route_short_name));
        routes.dedup_by(|a, b| a.network == b.network && a.route_short_name == b.route_short_name);

        routes
    }
}
