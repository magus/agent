use super::context::Context;
use std::io;
use std::time::Instant;

pub(super) fn run<'a>(
    context: &Context,
    scenario_list: impl IntoIterator<Item = &'a Scenario>,
) -> io::Result<()> {
    let mut result = Ok(());

    // Finish the remaining captures and return the first error.
    for scenario in scenario_list {
        let start = Instant::now();
        let home = context.home.join(scenario.name);
        let case = Context {
            home: &home,
            ..*context
        };

        let outcome = std::fs::create_dir(&home).and_then(|()| (scenario.run)(&case));
        let seconds = start.elapsed().as_secs_f64();
        eprintln!("Scenario {}: {seconds:.2}s", scenario.name);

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
    pub estimated_seconds: EstimatedSeconds,
    pub run: fn(&Context) -> io::Result<()>,
}

pub(super) struct EstimatedSeconds {
    pub iphone: u32,
}

#[cfg(test)]
#[path = "runner_test.rs"]
mod runner_test;
