use super::scenarios::{Device, Scenarios};
use super::simulator;
use super::test_home::TestHome;
use std::{io, path::Path};

#[test]
fn workspace_entry() -> io::Result<()> {
    super::check_entry_captures("iphone", capture)
}

fn capture(path: &Path) -> io::Result<()> {
    simulator::Simulator::build_ui_tests()?;
    std::thread::scope(|scope| {
        let join = scope.spawn(|| run_on_simulator(path, |tests| tests.join()));
        let creation = run_on_simulator(path, |tests| tests.creation());
        creation.and(join.join().expect("Join workspace capture panicked"))
    })
}

fn run_on_simulator(path: &Path, run: fn(&Scenarios) -> io::Result<()>) -> io::Result<()> {
    let simulator = simulator::Simulator::new(path);
    simulator.set_gallery_appearance();

    let home = TestHome::new()?;
    let endpoint = simulator.home("com.iamnoah.agent")?.join("service.json");
    let result = run(&Scenarios {
        home: &home.0,
        endpoint: &endpoint,
        device: &Phone {
            simulator: &simulator,
            endpoint: &endpoint,
        },
    });

    let container = simulator.home("com.iamnoah.agent.layout-tests.xctrunner")?;
    super::copy_captures(&container, path)?;

    result
}

struct Phone<'a> {
    simulator: &'a simulator::Simulator,
    endpoint: &'a Path,
}

impl Device for Phone<'_> {
    fn check(&self, test: &str) -> io::Result<()> {
        if !self.simulator.check(test, self.endpoint) {
            return Err(io::Error::other(format!("iPhone UI test failed: {test}")));
        }
        Ok(())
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
