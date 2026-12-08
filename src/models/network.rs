use laravel::prelude::*;
use serde::{Deserialize, Serialize};

pub const SIM_PROJECT_ID: i32 = 332;
pub const METROPOLITAN_PROJECT_ID: i32 = 625;

/// A bus network, which the source keeps as a project of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Network {
    #[default]
    Sim,
    Metropolitan,
}

impl Network {
    pub fn project_id(self) -> i32 {
        match self {
            Network::Sim => SIM_PROJECT_ID,
            Network::Metropolitan => METROPOLITAN_PROJECT_ID,
        }
    }

    pub fn of_project(project_id: i32) -> Option<Network> {
        match project_id {
            SIM_PROJECT_ID => Some(Network::Sim),
            METROPOLITAN_PROJECT_ID => Some(Network::Metropolitan),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_network_is_one_project_of_the_source() {
        assert_eq!(Network::Sim.project_id(), 332);
        assert_eq!(Network::Metropolitan.project_id(), 625);
        assert_eq!(Network::of_project(625), Some(Network::Metropolitan));
        assert_eq!(Network::of_project(332), Some(Network::Sim));
        assert_eq!(Network::of_project(1), None);
    }
}
