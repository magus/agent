use super::runner::Scenario;
use super::scenarios::*;

pub(super) const ALL: &[Scenario] = &[
    Scenario::new(welcome::run),
    Scenario::new(secret_key::run),
    Scenario::new(join_workspace::run).on_second_simulator(),
    Scenario::new(workspace::run),
];

pub(super) fn iphone_groups() -> (Vec<&'static Scenario>, Vec<&'static Scenario>) {
    ALL.iter().partition(|scenario| !scenario.second_simulator)
}
