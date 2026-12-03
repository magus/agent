use std::process::Command;

fn simctl() -> Command {
    let mut command = Command::new("xcrun");
    command.arg("simctl");
    command
}

pub(super) struct Simulator {
    id: String,
    suite: &'static str,
}

impl Drop for Simulator {
    fn drop(&mut self) {
        let result = simctl().args(["delete", &self.id]).status();
        if !result.is_ok_and(|status| status.success()) {
            eprintln!("Could not delete test simulator {}", self.id);
            assert!(std::thread::panicking(), "Simulator cleanup failed");
        }
    }
}

impl Simulator {
    pub(super) fn new(suite: &'static str) -> Self {
        let output = simctl()
            .args([
                "create",
                "Agent UI tests",
                "com.apple.CoreSimulator.SimDeviceType.iPhone-17e",
            ])
            .arg("com.apple.CoreSimulator.SimRuntime.iOS-26-5")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "Could not create simulator: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let simulator = Simulator {
            id: String::from_utf8(output.stdout).unwrap().trim().to_owned(),
            suite,
        };
        let id = simulator.id.as_str();
        let boot = simctl().args(["boot", id]).status().unwrap();
        assert!(boot.success(), "Simulator boot failed");

        // Prepare the signed app while the simulator finishes booting.
        let bundle = super::test_build::simulator_app();
        let ready = simctl().args(["bootstatus", id, "-b"]).status().unwrap();
        assert!(ready.success(), "Simulator boot did not finish");

        assert!(
            simctl()
                .args(["install", id])
                .arg(bundle)
                .status()
                .unwrap()
                .success(),
            "Simulator install failed"
        );
        simulator
    }

    pub(super) fn set_gallery_appearance(&self) {
        let id = self.id.as_str();
        for args in [
            vec![
                "status_bar",
                id,
                "override",
                "--time",
                "9:41",
                "--batteryState",
                "charged",
                "--batteryLevel",
                "100",
            ],
            vec!["ui", id, "appearance", "dark"],
        ] {
            assert!(simctl().args(args).status().unwrap().success());
        }
    }

    pub(super) fn home(&self, app_id: &str) -> std::path::PathBuf {
        let id = self.id.as_str();
        let container = simctl()
            .args(["get_app_container", id, app_id, "data"])
            .output()
            .unwrap();
        assert!(container.status.success());
        let path = String::from_utf8(container.stdout).unwrap();
        std::path::PathBuf::from(path.trim())
    }

    pub(super) fn stop(&self) {
        assert!(
            simctl()
                .args(["terminate", &self.id, "com.iamnoah.agent"])
                .status()
                .unwrap()
                .success()
        );
    }

    pub(super) fn launch(&self) {
        let id = self.id.as_str();
        let app_id = "com.iamnoah.agent";
        let home = self.home(app_id);
        let status = simctl()
            .env(
                "SIMCTL_CHILD_AGENT_LOCAL_WORKSPACE_SERVICE",
                home.join("service.json"),
            )
            .args(["launch", id, app_id])
            .status()
            .unwrap();
        assert!(status.success(), "Could not launch Agent");
    }

    pub(super) fn check(&self, class: &str, method: Option<&str>) -> bool {
        let destination = format!("id={}", self.id);
        let only = format!(
            "-only-testing:UITests/{class}{}",
            method.map(|m| format!("/{m}")).unwrap_or_default()
        );
        let result = Command::new("xcodebuild")
            .env(
                "TEST_RUNNER_AGENT_GALLERY_ENDPOINT",
                self.home("com.iamnoah.agent").join("service.json"),
            )
            .args([
                "test",
                "-project",
                "tests/ui/UITests.xcodeproj",
                "-scheme",
                "UITests",
                "-destination",
                &destination,
                "-parallel-testing-enabled",
                "NO",
                "-derivedDataPath",
                &format!(".build/xctest-{}", self.suite),
                &only,
            ])
            .status()
            .unwrap();
        result.success()
    }
}
