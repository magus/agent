use super::test_build;
use std::io;
use std::path::Path;
use std::process::{Child, Command};

pub(super) struct Mac {
    process: Child,
}

impl Mac {
    pub(super) fn launch(home: &Path) -> io::Result<Self> {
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

    pub(super) fn check_and_quit(
        mut self,
        driver: &Path,
        case: &str,
        gallery: &Path,
    ) -> io::Result<()> {
        let status = Command::new(driver)
            .arg(self.process.id().to_string())
            .arg(case)
            .arg(gallery)
            .status()
            .map_err(|error| io::Error::other(format!("Run {case}: {error}")))?;
        if !status.success() {
            return Err(io::Error::other(format!(
                "UI check exited {status}: {case}"
            )));
        }
        let exit = self.process.wait()?;
        if !exit.success() {
            return Err(io::Error::other(format!("Agent exited {exit}")));
        }
        Ok(())
    }
}

impl Drop for Mac {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
