use super::{Context, Device, RunnerHome, TempDir, runner, scenario_list};
use crate::service::simulator::Simulator;
use std::sync::Arc;
use std::thread::{self, ScopedJoinHandle};
use std::time::{Duration, Instant};
use std::{cmp::Reverse, io, path::Path};

const PLATFORM: &str = "iphone";
const RUNNER_ID: &str = "com.iamnoah.agent.layout-tests.xctrunner";

#[test]
fn workspace_entry() -> io::Result<()> {
    super::verify_captures(PLATFORM, capture)
}

fn capture(path: &Path) -> io::Result<()> {
    let group_list = schedule(scenario_list::selected(PLATFORM)?, Simulator::count());

    thread::scope(|scope| {
        let mut worker_list = Vec::new();
        let count = group_list.len();
        for (index, group) in group_list.into_iter().enumerate() {
            let simulator = Arc::new(Simulator::claim(index + 1));
            let device = Arc::clone(&simulator);
            let worker = scope.spawn(move || run_on_simulator(&device, path, group));

            if index + 1 < count {
                wait_for_first_capture(&simulator, &worker);
            }
            worker_list.push(worker);
        }

        let mut result = Ok(());
        for worker in worker_list {
            let outcome = worker.join().expect("Simulator worker panicked");
            result = result.and(outcome);
        }
        result
    })
}

// Installing the next app can push Welcome's first frame past its two-second deadline.
// XCTest creates its container at launch and the gallery on the first capture.
fn wait_for_first_capture(simulator: &Simulator, worker: &ScopedJoinHandle<'_, io::Result<()>>) {
    let start = Instant::now();
    let mut gallery = None;
    while !worker.is_finished() && start.elapsed() < Duration::from_secs(15) {
        if gallery.is_none() {
            gallery = simulator
                .home(RUNNER_ID)
                .ok()
                .map(|home| home.join("Documents/gallery"));
        }
        if gallery.as_ref().is_some_and(|path| path.is_dir()) {
            return;
        }
        thread::sleep(Duration::from_millis(200));
    }
}

pub(super) fn schedule(
    mut pending: Vec<&runner::Scenario>,
    simulator_count: usize,
) -> Vec<Vec<&runner::Scenario>> {
    let count = simulator_count.min(pending.len());
    if count == 1 {
        return vec![pending];
    }

    // Assign the longest remaining scenario to the least busy simulator.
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
    simulator: &Arc<Simulator>,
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

    // Keep partial captures without replacing a launch error if XCTest never installed.
    let captures = simulator
        .home(RUNNER_ID)
        .and_then(|container| super::copy_captures(PLATFORM, &container, path));
    result.and(captures)
}

struct Phone<'a> {
    simulator: &'a Arc<Simulator>,
    endpoint: &'a Path,
}

impl Device for Phone<'_> {
    fn check(&self, test: &str) -> io::Result<()> {
        self.simulator.check(test, self.endpoint)
    }

    fn set_reduce_motion(&self, enabled: bool) -> io::Result<()> {
        self.simulator.set_reduce_motion(enabled)
    }

    fn runner_home(&self) -> RunnerHome {
        // XCTest can move the runner's container at launch.
        let simulator = Arc::clone(self.simulator);
        Box::new(move || simulator.home(RUNNER_ID))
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
