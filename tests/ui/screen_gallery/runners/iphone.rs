use super::{Context, Device, TempDir, runner, scenario_list};
use crate::service::simulator::Simulator;
use std::{cmp::Reverse, io, path::Path};

const PLATFORM: &str = "iphone";

#[test]
fn workspace_entry() -> io::Result<()> {
    super::verify_captures(PLATFORM, capture)
}

fn capture(path: &Path) -> io::Result<()> {
    let group_list = schedule(scenario_list::selected()?, Simulator::count());

    std::thread::scope(|scope| {
        let mut worker_list = Vec::new();
        for (index, group) in group_list.into_iter().enumerate() {
            let simulator = Simulator::claim(index + 1);
            worker_list.push(scope.spawn(move || run_on_simulator(&simulator, path, group)));
        }

        let mut result = Ok(());
        for worker in worker_list {
            let outcome = worker.join().expect("Simulator worker panicked");
            result = result.and(outcome);
        }
        result
    })
}

pub(super) fn schedule(
    scenario_list: &[runner::Scenario],
    simulator_count: usize,
) -> Vec<Vec<&runner::Scenario>> {
    let count = simulator_count.min(scenario_list.len());
    if count == 1 {
        return vec![scenario_list.iter().collect()];
    }

    // Assign the longest remaining scenario to the least busy simulator.
    let mut pending: Vec<_> = scenario_list.iter().collect();
    pending.sort_by_key(|scenario| Reverse(scenario.estimated_seconds.iphone));

    let mut group_list = vec![Vec::new(); count];
    let mut seconds_by_slot = vec![0; count];
    for scenario in pending {
        let slot = (0..count).min_by_key(|&i| seconds_by_slot[i]).unwrap();
        group_list[slot].push(scenario);
        seconds_by_slot[slot] += scenario.estimated_seconds.iphone;
    }
    group_list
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
