use super::runner::Scenario;
use super::scenarios::*;

pub(super) const ALL: &[Scenario] = &[
    Scenario::new(welcome),
    Scenario::new(secret_key),
    Scenario::new(join_workspace).on_second_simulator(),
    Scenario::new(workspace),
];

pub(super) fn iphone_groups() -> (Vec<&'static Scenario>, Vec<&'static Scenario>) {
    ALL.iter().partition(|scenario| !scenario.second_simulator)
}
