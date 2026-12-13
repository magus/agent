use super::context::Context;
use std::io;

pub(super) fn run<'a>(
    context: &Context,
    scenario_list: impl IntoIterator<Item = &'a Scenario>,
) -> io::Result<()> {
    let mut result = Ok(());
    // Finish the remaining captures and return the first error.
    for scenario in scenario_list {
        let outcome = (scenario.run)(context);
        result = result.and(outcome);
    }
    result
}

pub(super) fn focused_scenario() -> Option<String> {
    std::env::var("AGENT_GALLERY_SCENARIO")
        .ok()
        .filter(|name| !name.is_empty())
}

pub(super) struct Scenario {
    pub name: &'static str,
    run: fn(&Context) -> io::Result<()>,
    pub second_simulator: bool,
}

impl Scenario {
    pub(super) const fn new(name: &'static str, run: fn(&Context) -> io::Result<()>) -> Self {
        Self {
            name,
            run,
            second_simulator: false,
        }
    }

    pub(super) const fn on_second_simulator(mut self) -> Self {
        self.second_simulator = true;
        self
    }
}
