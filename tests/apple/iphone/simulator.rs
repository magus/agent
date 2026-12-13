use std::process::Command;
use std::time::Instant;

fn simctl() -> Command {
    let mut command = Command::new("xcrun");
    command.arg("simctl");
    command
}

pub(super) struct Simulator {
    id: String,
    registration: Option<std::path::PathBuf>,
    result_directory: std::path::PathBuf,
}

impl Drop for Simulator {
    fn drop(&mut self) {
        let start = Instant::now();
        let result = simctl().args(["delete", &self.id]).status();
        if result.is_ok_and(|status| status.success()) {
            eprintln!("Deleted test simulator in {:.2?}", start.elapsed());
            if let Some(path) = &self.registration {
                let _ = std::fs::remove_file(path);
            }
        } else {
            eprintln!("Could not delete test simulator {}", self.id);
            assert!(std::thread::panicking(), "Simulator cleanup failed");
        }
    }
}

impl Simulator {
    pub(super) fn new(gallery: &std::path::Path) -> Self {
        let start = Instant::now();
        let template = test_template();
        // Register the unique name before simctl can create a device.
        let token = uuid::Uuid::new_v4().to_string();
        let name = format!("Agent UI tests {token}");
        let registration = std::env::var_os("AGENT_TEST_SIMULATOR_DIR")
            .map(|dir| std::path::PathBuf::from(dir).join(token));
        if let Some(path) = &registration {
            std::fs::File::create_new(path).expect("register disposable simulator");
        }

        let id = simctl_output(&["clone", &template, &name]);
        let simulator = Simulator {
            id,
            registration,
            result_directory: gallery.with_file_name("diagnostics").join("iphone"),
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
        eprintln!("UI test simulator ready in {:.2?}", start.elapsed());
        simulator
    }

    pub(super) fn clipboard(&self) -> std::io::Result<std::process::Output> {
        simctl().args(["pbpaste", &self.id]).output()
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
            vec![
                "spawn",
                id,
                "defaults",
                "write",
                "com.apple.Accessibility",
                "PrefersNonBlinkingCursorIndicator",
                "-bool",
                "YES",
            ],
        ] {
            assert!(simctl().args(args).status().unwrap().success());
        }
    }

    pub(super) fn home(&self, app_id: &str) -> std::io::Result<std::path::PathBuf> {
        let id = self.id.as_str();
        let container = simctl()
            .args(["get_app_container", id, app_id, "data"])
            .output()?;
        if !container.status.success() {
            return Err(std::io::Error::other(String::from_utf8_lossy(
                &container.stderr,
            )));
        }
        let path = String::from_utf8(container.stdout).map_err(std::io::Error::other)?;
        Ok(std::path::PathBuf::from(path.trim()))
    }

    pub(super) fn verify_retired_link(&self) -> std::io::Result<()> {
        let result = simctl()
            .args(["openurl", &self.id, "agent-workspace://link/old"])
            .output()?;
        let error = String::from_utf8_lossy(&result.stderr);
        let unregistered = !result.status.success()
            && (error.contains("-10814")
                || error.contains("LSApplicationWorkspaceErrorDomain, code=115"));
        if !unregistered {
            return Err(std::io::Error::other(format!(
                "Expected an unregistered URL scheme: {error}"
            )));
        }
        Ok(())
    }

    pub(super) fn build_ui_tests() -> std::io::Result<()> {
        let start = Instant::now();
        let status = Command::new("xcodebuild")
            .args([
                "build-for-testing",
                "-project",
                "tests/ui/UITests.xcodeproj",
                "-scheme",
                "iphone",
                "-destination",
                "generic/platform=iOS Simulator",
                "-derivedDataPath",
                ".build/UITests",
            ])
            .status()?;
        if !status.success() {
            return Err(std::io::Error::other("Could not build iPhone UI tests"));
        }
        eprintln!("XCTest bundle ready in {:.2?}", start.elapsed());
        Ok(())
    }

    pub(super) fn check(&self, test: &str, endpoint: &std::path::Path) -> bool {
        std::fs::create_dir_all(&self.result_directory).expect("create XCTest result directory");
        let name = test.replace('/', "-");
        let bundle = self
            .result_directory
            .join(format!("{name}-{}.xcresult", self.id));
        let destination = format!("id={}", self.id);
        let start = Instant::now();
        let result = Command::new("xcodebuild")
            .env("TEST_RUNNER_AGENT_LOCAL_WORKSPACE_SERVICE", endpoint)
            .args([
                "test-without-building",
                "-project",
                "tests/ui/UITests.xcodeproj",
                "-scheme",
                "iphone",
                "-destination",
                &destination,
                "-parallel-testing-enabled",
                "NO",
                "-derivedDataPath",
                ".build/UITests",
            ])
            .arg("-resultBundlePath")
            .arg(bundle)
            .arg(format!("-only-testing:iphone/{test}"))
            .status()
            .unwrap();
        eprintln!("xcodebuild {test}: {:.2?}", start.elapsed());
        result.success()
    }
}

fn test_template() -> String {
    // A clone gets its own data directory. The template never contains Agent or its fixtures.
    let name = "Agent Test Template";
    let runtime = "com.apple.CoreSimulator.SimRuntime.iOS-26-5";
    let model = "com.apple.CoreSimulator.SimDeviceType.iPhone-17e";
    let lock_path = std::env::temp_dir().join("agent-iphone-17e-26.5-template.lock");
    let lock = std::fs::File::create(lock_path).unwrap();
    lock.lock().unwrap();

    let listing = simctl_output(&["list", "devices", "available", "-j"]);
    let devices: serde_json::Value = serde_json::from_str(&listing).unwrap();
    if let Some(list) = devices["devices"][runtime].as_array() {
        // Reuse installations that still have the previous template name.
        for template_name in [name, "Agent clean iPhone 17e (26.5)"] {
            let template = list.iter().find(|device| {
                device["name"] == template_name && device["deviceTypeIdentifier"] == model
            });

            if let Some(device) = template {
                let id = device["udid"].as_str().unwrap();
                if device["state"] != "Shutdown" {
                    simctl_output(&["shutdown", id]);
                }
                if template_name != name {
                    simctl_output(&["rename", id, name]);
                }

                return id.to_owned();
            }
        }
    }

    let id = simctl_output(&["create", "Preparing Agent test simulator", model, runtime]);
    let initialize = [
        vec!["bootstatus", &id, "-b"],
        vec!["shutdown", &id],
        vec!["rename", &id, name],
    ];
    for args in initialize {
        if !simctl().args(&args).status().unwrap().success() {
            let _ = simctl().args(["delete", &id]).status();
            panic!("simctl {args:?} failed while preparing the clean simulator");
        }
    }
    id
}

fn simctl_output(args: &[&str]) -> String {
    let output = simctl().args(args).output().unwrap();
    assert!(
        output.status.success(),
        "simctl {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}
