use super::test_build;
use std::io;
use std::path::Path;
use std::process::{Child, Command};

pub(super) struct Mac {
    process: Child,
}

impl Mac {
    fn launch(home: &Path) -> io::Result<Self> {
        let executable = test_build::mac_app().join("Contents/MacOS/AgentApp");
        let process = Command::new("/usr/bin/sandbox-exec")
            .args(["-f", "tests/apple/mac/loopback.sb"])
            .arg(executable)
            .env("HOME", home)
            .env("CFFIXED_USER_HOME", home)
            .env("AGENT_LOCAL_WORKSPACE_SERVICE", home.join("service.json"))
            .spawn()
            .map_err(|error| io::Error::other(format!("Launch Mac app: {error}")))?;
        Ok(Self { process })
    }

    pub(super) fn build_ui_tests() -> io::Result<()> {
        // Verify the guest desktop before starting Xcode or opening Agent.
        test_build::mac_app();
        let status = xcodebuild()
            .args(["-quiet", "build-for-testing"])
            .status()?;
        if !status.success() {
            return Err(io::Error::other(format!("Build Mac UI tests: {status}")));
        }

        Ok(())
    }

    pub(super) fn check(home: &Path, test: &str) -> io::Result<()> {
        let app = Self::launch(home)?;
        let ready = Command::new("./prepare_window")
            .arg(app.process.id().to_string())
            .status()?;
        if !ready.success() {
            return Err(io::Error::other(format!(
                "Prepare window for {test}: {ready}"
            )));
        }

        let status = xcodebuild()
            .env("TEST_RUNNER_AGENT_TEST_MAC_APP", test_build::mac_app())
            .arg("test-without-building")
            .arg(format!("-only-testing:macos/{test}"))
            .status()?;
        if !status.success() {
            return Err(io::Error::other(format!("Mac UI test {test}: {status}")));
        }

        Ok(())
    }
}

fn xcodebuild() -> Command {
    let mut command = Command::new("xcodebuild");
    command.args([
        "-project",
        "tests/ui/UITests.xcodeproj",
        "-scheme",
        "macos",
        "-destination",
        "platform=macOS,arch=arm64",
        "-derivedDataPath",
        "derived",
        "-parallel-testing-enabled",
        "NO",
    ]);
    command
}

impl Drop for Mac {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
