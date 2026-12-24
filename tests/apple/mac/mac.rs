use super::vm_app_paths;
use std::io;
use std::path::Path;
use std::process::{Child, Command};
use std::time::Instant;

pub(super) struct Mac {
    process: Child,
}

impl Mac {
    pub(super) fn set_reduce_motion(enabled: bool) -> io::Result<()> {
        // Check the VM before changing its display settings, even on the first launch.
        vm_app_paths::mac_app();
        let value = if enabled { "YES" } else { "NO" };
        let status = Command::new("/usr/bin/defaults")
            .args([
                "write",
                "com.apple.universalaccess",
                "reduceMotion",
                "-bool",
                value,
            ])
            .status()?;
        if !status.success() {
            return Err(io::Error::other(format!("Set Mac Reduce Motion: {status}")));
        }
        Ok(())
    }

    fn launch(home: &Path) -> io::Result<Self> {
        let executable = vm_app_paths::mac_app().join("Contents/MacOS/AgentApp");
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

    pub(super) fn check(home: &Path, test: &str) -> io::Result<()> {
        let start = Instant::now();
        let app = Self::launch(home)?;
        let mut xcode = xcodebuild()
            .env("TEST_RUNNER_AGENT_TEST_MAC_APP", vm_app_paths::mac_app())
            .arg("test-without-building")
            .arg(format!("-only-testing:macos/{test}"))
            .spawn()?;
        let ready = Command::new("./prepare_window")
            .arg(app.process.id().to_string())
            .status();
        eprintln!("Launch {test}: {:.2?}", start.elapsed());

        let status = xcode.wait()?;
        let ready = ready?;
        if !ready.success() {
            return Err(io::Error::other(format!(
                "Prepare window for {test}: {ready}"
            )));
        }
        eprintln!("xcodebuild {test}: {:.2?}", start.elapsed());
        if !status.success() {
            return Err(io::Error::other(format!("Mac UI test {test}: {status}")));
        }

        Ok(())
    }
}

fn xcodebuild() -> Command {
    let mut command = Command::new("xcodebuild");
    command.args([
        "-xctestrun",
        "macos.xctestrun",
        "-destination",
        "platform=macOS,arch=arm64",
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
