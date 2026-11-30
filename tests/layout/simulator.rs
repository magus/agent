use std::process::Command;

fn simctl() -> Command {
    let mut command = Command::new("xcrun");
    command.arg("simctl");
    command
}

struct Simulator(String);

impl Drop for Simulator {
    fn drop(&mut self) {
        let result = simctl().args(["delete", &self.0]).status();
        if !result.is_ok_and(|status| status.success()) {
            eprintln!("Could not delete test simulator {}", self.0);
            assert!(std::thread::panicking(), "Simulator cleanup failed");
        }
    }
}

#[test]
fn layout() {
    let output = simctl()
        .args([
            "create",
            "Agent UI tests",
            "com.apple.CoreSimulator.SimDeviceType.iPhone-17e",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "Could not create simulator: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let simulator = Simulator(String::from_utf8(output.stdout).unwrap().trim().to_owned());
    let id = simulator.0.as_str();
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
    let app_id = "com.iamnoah.agent";
    let container = simctl()
        .args(["get_app_container", id, app_id, "data"])
        .output()
        .unwrap();
    assert!(container.status.success());
    let path = String::from_utf8(container.stdout).unwrap();
    let home = std::path::Path::new(path.trim());
    super::mock_service::start(
        home,
        |_| crate::protocol::ConversationView {
            entry_list: vec![crate::protocol::Entry::text("Agent", "Layout example")],
            ..Default::default()
        },
        |_| Ok(None),
    )
    .unwrap();
    let status = simctl()
        .env(
            "SIMCTL_CHILD_AGENT_LOCAL_WORKSPACE_SERVICE",
            home.join("service.json"),
        )
        .args(["launch", id, app_id])
        .status()
        .unwrap();
    assert!(status.success(), "Could not launch Agent");
    let destination = format!("id={id}");
    let result = Command::new("xcodebuild")
        .args([
            "test",
            "-project",
            "tests/layout/Layout.xcodeproj",
            "-scheme",
            "Layout",
            "-destination",
            &destination,
            "-parallel-testing-enabled",
            "NO",
            "-derivedDataPath",
            ".build/layout-xctest",
        ])
        .status()
        .unwrap();
    assert!(result.success(), "iPhone layout test failed");
}
