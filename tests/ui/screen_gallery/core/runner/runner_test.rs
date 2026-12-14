use super::super::{device::Device, runners::scenario_named, temp_dir::TempDir};
use super::{Context, run};
use std::cell::RefCell;
use std::io;
use std::process::Output;

#[test]
fn a_failed_role_still_runs_the_next_role_and_scenario() -> io::Result<()> {
    let directory = TempDir::new()?;
    let endpoint = directory.0.join("service.json");
    let device = FailingDevice::default();
    let context = Context {
        home: &directory.0,
        endpoint: &endpoint,
        device: &device,
    };

    let selected = [scenario_named("workspace")?, scenario_named("welcome")?];
    let error = run(&context, selected).unwrap_err();

    let test_list = device.test_list.into_inner();
    assert_eq!(test_list.len(), 3);
    assert_eq!(error.to_string(), test_list[0]);
    assert_ne!(test_list[0], test_list[1]);
    assert!(test_list[2].starts_with("WelcomeTests/"));

    for scenario in selected {
        assert!(directory.0.join(scenario.name).is_dir());
    }
    Ok(())
}

#[derive(Default)]
struct FailingDevice {
    test_list: RefCell<Vec<String>>,
}

impl Device for FailingDevice {
    fn check(&self, test: &str) -> io::Result<()> {
        self.test_list.borrow_mut().push(test.to_owned());
        Err(io::Error::other(test.to_owned()))
    }

    fn verify_retired_link(&self) -> io::Result<()> {
        Ok(())
    }

    fn clipboard(&self) -> io::Result<Output> {
        unreachable!()
    }

    fn name(&self) -> &'static str {
        "Test device"
    }
}
