use super::runner::{Scenario, focused_scenario};
use super::scenarios::*;
use std::io;

macro_rules! scenario {
    ($screen:ident) => {
        Scenario::new(stringify!($screen), $screen::run)
    };
}

const ALL: &[Scenario] = &[
    scenario!(welcome),
    scenario!(secret_key),
    scenario!(join_workspace).on_second_simulator(),
    scenario!(workspace),
];

pub(super) fn selected() -> io::Result<&'static [Scenario]> {
    let Some(name) = focused_scenario() else {
        return Ok(ALL);
    };

    let scenario = ALL
        .iter()
        .find(|scenario| scenario.name == name)
        .ok_or_else(|| io::Error::other(format!("Unknown gallery scenario: {name}")))?;
    Ok(std::slice::from_ref(scenario))
}
