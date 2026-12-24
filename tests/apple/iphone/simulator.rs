use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;
use std::{fs, io};

pub(super) struct Simulator {
    id: String,
}

impl Simulator {
    pub(super) fn count() -> usize {
        device_template().simulator_count.get()
    }

    pub(super) fn claim(slot: usize) -> Self {
        let start = Instant::now();
        let id = claim_device(slot);

        let install = simctl()
            .args(["install", &id])
            .arg(super::vm_app_paths::simulator_app())
            .status()
            .unwrap();
        assert!(install.success(), "Simulator install failed");
        eprintln!("UI test simulator ready in {:.2?}", start.elapsed());

        Self { id }
    }

    pub(super) fn clipboard(&self) -> io::Result<std::process::Output> {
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

    pub(super) fn home(&self, app_id: &str) -> io::Result<PathBuf> {
        let id = self.id.as_str();
        let container = simctl()
            .args(["get_app_container", id, app_id, "data"])
            .output()?;
        if !container.status.success() {
            return Err(io::Error::other(String::from_utf8_lossy(&container.stderr)));
        }
        let path = String::from_utf8(container.stdout).map_err(io::Error::other)?;
        Ok(PathBuf::from(path.trim()))
    }

    pub(super) fn verify_retired_link(&self) -> io::Result<()> {
        let result = simctl()
            .args(["openurl", &self.id, "agent-workspace://link/old"])
            .output()?;
        let error = String::from_utf8_lossy(&result.stderr);
        let unregistered = !result.status.success()
            && (error.contains("-10814")
                || error.contains("LSApplicationWorkspaceErrorDomain, code=115"));
        if !unregistered {
            return Err(io::Error::other(format!(
                "Expected an unregistered URL scheme: {error}"
            )));
        }
        Ok(())
    }

    pub(super) fn set_reduce_motion(&self, enabled: bool) -> io::Result<()> {
        let value = if enabled { "YES" } else { "NO" };
        let status = simctl()
            .args([
                "spawn",
                &self.id,
                "defaults",
                "write",
                "com.apple.Accessibility",
            ])
            .args(["ReduceMotionEnabled", "-bool", value])
            .status()?;
        if !status.success() {
            return Err(io::Error::other(format!(
                "Set iPhone Reduce Motion: {status}"
            )));
        }
        Ok(())
    }

    pub(super) fn check(&self, test: &str, endpoint: &Path) -> io::Result<()> {
        let directory = Path::new("diagnostics");
        fs::create_dir_all(directory)?;
        let name = test.replace('/', "-");
        let bundle = directory.join(format!("{name}-{}.xcresult", self.id));
        let destination = format!("id={}", self.id);

        let start = Instant::now();
        let result = Command::new("xcodebuild")
            .env("TEST_RUNNER_AGENT_LOCAL_WORKSPACE_SERVICE", endpoint)
            .args(["test-without-building", "-xctestrun", "iphone.xctestrun"])
            .args([
                "-destination",
                &destination,
                "-parallel-testing-enabled",
                "NO",
            ])
            .arg("-resultBundlePath")
            .arg(bundle)
            .arg(format!("-only-testing:iphone/{test}"))
            .status()?;
        eprintln!("xcodebuild {test}: {:.2?}", start.elapsed());
        if !result.success() {
            return Err(io::Error::other(format!("iPhone UI test {test}: {result}")));
        }
        Ok(())
    }
}

#[derive(serde::Deserialize)]
struct Device {
    simulator_count: std::num::NonZeroUsize,
    clone_name_prefix: String,
    runtime: String,
    model: String,
}

fn device_template() -> Device {
    serde_json::from_str(include_str!("device.json")).unwrap()
}

fn claim_device(slot: usize) -> String {
    let model = Command::new("/usr/sbin/sysctl")
        .args(["-n", "hw.model"])
        .output()
        .unwrap();
    assert!(
        model.status.success() && model.stdout.starts_with(b"VirtualMac"),
        "Prepared simulators must be inside a disposable VM"
    );

    let template = device_template();
    let directory = std::env::home_dir()
        .expect("Missing VM home")
        .join("gallery-phones");
    let device = fs::read_to_string(directory.join(slot.to_string())).unwrap();
    let id = device.trim();
    let inventory = simctl_output(&["list", "devices", "available", "-j"]);
    let devices: Value = serde_json::from_str(&inventory).unwrap();
    let name = format!("{} {slot}", template.clone_name_prefix);
    let candidate = &devices["devices"][&template.runtime];
    assert!(
        matches_device(candidate, id, &name, &template.model),
        "Missing or unexpected prepared iPhone {slot}"
    );

    // A restored device belongs to one worker for the life of this VM.
    fs::File::create_new(directory.join(format!("{id}.claimed"))).expect("claim prepared iPhone");
    simctl_output(&["bootstatus", id]);
    let applications = simctl_output(&["listapps", id]);
    let inventory_path = directory.join(format!("{id}.plist"));
    fs::write(&inventory_path, applications).unwrap();

    let output = Command::new("plutil")
        .args(["-convert", "json", "-o", "-"])
        .arg(inventory_path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "Cannot read simulator app inventory"
    );
    let app_by_id: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        clean(&app_by_id),
        "Expected a clean simulator with no Agent installation"
    );
    id.to_owned()
}

fn matches_device(list: &Value, id: &str, name: &str, model: &str) -> bool {
    let Some(devices) = list.as_array() else {
        return false;
    };

    devices.iter().any(|device| {
        device["udid"] == id
            && device["name"] == name
            && device["deviceTypeIdentifier"] == model
            && device["state"] == "Booted"
    })
}

fn clean(app_by_id: &Value) -> bool {
    app_by_id["com.apple.Preferences"].is_object()
        && app_by_id.get("com.iamnoah.agent").is_none()
        && app_by_id
            .get("com.iamnoah.agent.layout-tests.xctrunner")
            .is_none()
}

fn simctl() -> Command {
    let mut command = Command::new("xcrun");
    command.arg("simctl");
    command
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

#[cfg(test)]
#[path = "simulator_test.rs"]
mod simulator_test;
