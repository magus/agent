use super::{Context, Device, TempDir};
use crate::service::simulator;
use std::{io, path::Path};

#[test]
fn workspace_entry() -> io::Result<()> {
    super::check_entry_captures("iphone", capture)
}

fn capture(path: &Path) -> io::Result<()> {
    simulator::Simulator::build_ui_tests()?;

    // Boot one at a time. Start the longer group while the second simulator boots.
    let first = simulator::Simulator::new(path);
    std::thread::scope(|scope| {
        let creation = scope.spawn(move || run_on_simulator(first, path, creation_and_roles));

        let second = simulator::Simulator::new(path);
        let joined = run_on_simulator(second, path, |tests| tests.join_workspace());
        creation
            .join()
            .expect("Workspace creation panicked")
            .and(joined)
    })
}

fn creation_and_roles(context: &Context) -> io::Result<()> {
    let welcome = context.welcome();
    let secret_key = context.secret_key();
    let workspace = context.workspace();

    welcome.and(secret_key).and(workspace)
}

fn run_on_simulator(
    simulator: simulator::Simulator,
    path: &Path,
    run: fn(&Context) -> io::Result<()>,
) -> io::Result<()> {
    simulator.set_gallery_appearance();

    let home = TempDir::new()?;
    let endpoint = simulator.home("com.iamnoah.agent")?.join("service.json");
    let result = run(&Context {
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
