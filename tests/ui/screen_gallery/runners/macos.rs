use super::{Context, Device, RunnerHome, TempDir, runner, scenario_list};
use crate::service::mac::Mac;
use std::path::{Path, PathBuf};
use std::{fs, io};

const PLATFORM: &str = "macos";

#[test]
fn workspace_entry() -> io::Result<()> {
    super::verify_captures(PLATFORM, capture)
}

fn capture(path: &Path) -> io::Result<()> {
    let result = run_tests();
    super::copy_captures(PLATFORM, &runner_home()?, path)?;

    result
}

fn runner_home() -> io::Result<PathBuf> {
    let home = std::env::home_dir().ok_or_else(|| io::Error::other("Missing VM home"))?;
    Ok(home.join("Library/Containers/com.iamnoah.agent.gallery-tests.xctrunner/Data"))
}

fn run_tests() -> io::Result<()> {
    let home = TempDir::new()?;
    let preferences = home.0.join("Library/Preferences");
    fs::create_dir_all(&preferences)?;
    fs::copy(
        "tests/ui/screen_gallery/core/capture/macos.plist",
        preferences.join("com.iamnoah.agent.plist"),
    )?;

    let endpoint = home.0.join("service.json");
    let context = Context {
        home: &home.0,
        endpoint: &endpoint,
        device: &Vm { home: &home.0 },
    };

    runner::run(&context, scenario_list::selected(PLATFORM)?)
}

struct Vm<'a> {
    home: &'a Path,
}

impl Device for Vm<'_> {
    fn check(&self, test: &str) -> io::Result<()> {
        Mac::check(self.home, test)
    }

    fn set_reduce_motion(&self, enabled: bool) -> io::Result<()> {
        Mac::set_reduce_motion(enabled)
    }

    fn runner_home(&self) -> RunnerHome {
        Box::new(runner_home)
    }

    fn verify_retired_link(&self) -> io::Result<()> {
        self.check("WelcomeTests/test_legacy_link")
    }

    fn clipboard(&self) -> io::Result<std::process::Output> {
        std::process::Command::new("/usr/bin/pbpaste").output()
    }

    fn name(&self) -> &'static str {
        "Studio Mac"
    }
}
