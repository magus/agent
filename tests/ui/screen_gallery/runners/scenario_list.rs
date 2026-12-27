use super::super::sections::MAC_ONLY;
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
    scenario!(devices),
    scenario!(clients),
    scenario!(loading),
    scenario!(toast),
    scenario!(settings),
];

pub(super) fn selected(platform: &str) -> io::Result<Vec<&'static Scenario>> {
    let supported = |name: &str| platform == "macos" || !MAC_ONLY.contains(&name);
    if let Some(name) = focused_scenario() {
        if !supported(&name) {
            return Err(io::Error::other(format!("{name} is available only on Mac")));
        }
        return Ok(vec![scenario_named(&name)?]);
    }

    Ok(ALL.iter().filter(|case| supported(case.name)).collect())
}

pub(in super::super) fn scenario_named(name: &str) -> io::Result<&'static Scenario> {
    ALL.iter()
        .find(|scenario| scenario.name == name)
        .ok_or_else(|| io::Error::other(format!("Unknown gallery scenario: {name}")))
}
