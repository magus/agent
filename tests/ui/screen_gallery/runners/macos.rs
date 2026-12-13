use super::mac::Mac;
use super::scenarios::{Device, Scenarios};
use super::test_home::TestHome;
use std::{fs, io, path::Path};

#[test]
fn workspace_entry() -> io::Result<()> {
    super::check_entry_captures("macos", capture)
}

fn capture(path: &Path) -> io::Result<()> {
    let result = run_tests();
    let home = std::env::home_dir().ok_or_else(|| io::Error::other("Missing guest home"))?;
    let container = home.join("Library/Containers/com.iamnoah.agent.gallery-tests.xctrunner/Data");
    super::copy_captures(&container, path)?;

    result
}

fn run_tests() -> io::Result<()> {
    let home = TestHome::new()?;
    let preferences = home.0.join("Library/Preferences");
    fs::create_dir_all(&preferences)?;
    fs::copy(
        "tests/ui/screen_gallery/core/capture/macos.plist",
        preferences.join("com.iamnoah.agent.plist"),
    )?;

    let endpoint = home.0.join("service.json");
    let scenarios = Scenarios {
        home: &home.0,
        endpoint: &endpoint,
        device: &Guest { home: &home.0 },
    };

    let creation = scenarios.creation();
    let joined = scenarios.join_workspace();
    creation.and(joined).and(scenarios.workspace())
}

struct Guest<'a> {
    home: &'a Path,
}

impl Device for Guest<'_> {
    fn check(&self, test: &str) -> io::Result<()> {
        Mac::check(self.home, test)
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
