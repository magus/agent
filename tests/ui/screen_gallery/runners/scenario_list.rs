use super::runner::{Scenario, focused_scenario};
use super::scenarios::*;
use std::io;

macro_rules! scenario {
    ($screen:ident) => {
        Scenario {
            name: stringify!($screen),
            estimated_seconds: $screen::ESTIMATED_SECONDS,
            run: $screen::run,
        }
    };
}

pub(super) const ALL: &[Scenario] = &[
    scenario!(secret_key),
    scenario!(join_workspace),
    scenario!(welcome),
    scenario!(workspace),
    scenario!(workspaces),
    scenario!(workspace_settings),
    scenario!(toast),
];

pub(super) fn selected() -> io::Result<&'static [Scenario]> {
    let Some(name) = focused_scenario() else {
        return Ok(ALL);
    };

    let scenario = scenario_named(&name)?;
    Ok(std::slice::from_ref(scenario))
}

pub(in super::super) fn scenario_named(name: &str) -> io::Result<&'static Scenario> {
    ALL.iter()
        .find(|scenario| scenario.name == name)
        .ok_or_else(|| io::Error::other(format!("Unknown gallery scenario: {name}")))
}
