use super::{Context, Device, TempDir, runner, scenario_list};
use crate::service::simulator::Simulator;
use std::{io, path::Path};

const PLATFORM: &str = "iphone";

#[test]
fn workspace_entry() -> io::Result<()> {
    super::verify_captures(PLATFORM, capture)
}

fn capture(path: &Path) -> io::Result<()> {
    let (primary, secondary): (Vec<_>, Vec<_>) = scenario_list::selected()?
        .iter()
        .partition(|scenario| !scenario.second_simulator);

    let first = Simulator::claim(1);
    if primary.is_empty() || secondary.is_empty() {
        return run_on_simulator(&first, path, [primary, secondary].concat());
    }

    std::thread::scope(|scope| {
        let first_run = scope.spawn(|| run_on_simulator(&first, path, primary));

        let second = Simulator::claim(2);
        let second_result = run_on_simulator(&second, path, secondary);
        let first_result = first_run.join().expect("First simulator panicked");
        first_result.and(second_result)
    })
}

fn run_on_simulator(
    simulator: &Simulator,
    path: &Path,
    scenario_list: Vec<&runner::Scenario>,
) -> io::Result<()> {
    simulator.set_gallery_appearance();

    let home = TempDir::new()?;
    let endpoint = simulator.home("com.iamnoah.agent")?.join("service.json");
    let context = Context {
        home: &home.0,
        endpoint: &endpoint,
        device: &Phone {
            simulator,
            endpoint: &endpoint,
        },
    };
    let result = runner::run(&context, scenario_list);

    let container = simulator.home("com.iamnoah.agent.layout-tests.xctrunner")?;
    super::copy_captures(PLATFORM, &container, path)?;

    result
}

struct Phone<'a> {
    simulator: &'a Simulator,
    endpoint: &'a Path,
}

impl Device for Phone<'_> {
    fn check(&self, test: &str) -> io::Result<()> {
        self.simulator.check(test, self.endpoint)
    }

    fn verify_retired_link(&self) -> io::Result<()> {
        self.simulator.verify_retired_link()
    }

    fn clipboard(&self) -> io::Result<std::process::Output> {
        self.simulator.clipboard()
    }

    fn name(&self) -> &'static str {
        "iPhone"
    }
}
