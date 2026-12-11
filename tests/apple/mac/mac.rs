use super::test_build;
use std::fs;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use uuid::Uuid;

pub(super) struct Home(pub(super) PathBuf);

impl Home {
    pub(super) fn new() -> io::Result<Self> {
        let path = Path::new("/tmp").join(format!("ag-{}", Uuid::new_v4().simple()));
        fs::DirBuilder::new().mode(0o700).create(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) struct Mac {
    process: Child,
}

impl Mac {
    pub(super) fn launch(home: &Home) -> io::Result<Self> {
        let executable = test_build::mac_app().join("Contents/MacOS/AgentApp");
        let process = Command::new("/usr/bin/sandbox-exec")
            .args(["-f", "tests/apple/mac/loopback.sb"])
            .arg(executable)
            .env("HOME", &home.0)
            .env("CFFIXED_USER_HOME", &home.0)
            .env("AGENT_LOCAL_WORKSPACE_SERVICE", home.0.join("service.json"))
            .spawn()
            .map_err(|error| io::Error::other(format!("Launch Mac app: {error}")))?;
        Ok(Self { process })
    }

    pub(super) fn check_and_quit(mut self, driver: &Path, args: &[&str]) -> io::Result<()> {
        let status = Command::new(driver)
            .arg(self.process.id().to_string())
            .args(args)
            .status()
            .map_err(|error| io::Error::other(format!("Run {args:?}: {error}")))?;
        if !status.success() {
            return Err(io::Error::other(format!(
                "UI check exited {status}: {args:?}"
            )));
        }
        let exit = self.process.wait()?;
        if !exit.success() {
            return Err(io::Error::other(format!("Agent exited {exit}")));
        }
        Ok(())
    }
}

pub(super) fn build_driver(home: &Home) -> io::Result<PathBuf> {
    let path = home.0.join("ui_driver");
    let status = Command::new("swiftc")
        .args([
            "tests/apple/mac/ui_driver.swift",
            "tests/ui/screen_gallery/screens/agent/save_key/check_save_key.swift",
            "tests/ui/screen_gallery/screens/agent/join_workspace/check_join_workspace.swift",
            "tests/ui/screen_gallery/screens/agent/workspace/check_workspace_member.swift",
            "tests/ui/screen_gallery/core/capture/capture_screen.swift",
        ])
        .arg("-o")
        .arg(&path)
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!("Build shell driver: {status}")));
    }
    Ok(path)
}

impl Drop for Mac {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
