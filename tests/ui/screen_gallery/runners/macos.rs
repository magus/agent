use super::build_driver::build_driver;
use super::mac;
use super::member_service::{self, MemberAccess};
use super::test_home::TestHome;
use std::{fs, io, path::Path};

#[test]
fn workspace_entry() -> io::Result<()> {
    super::check_entry_captures("macos", capture)
}

fn capture(path: &Path) -> io::Result<()> {
    let home = TestHome::new()?;
    let preferences = home.0.join("Library/Preferences");
    fs::create_dir_all(&preferences)?;
    fs::copy(
        "tests/ui/screen_gallery/core/capture/macos.plist",
        preferences.join("com.iamnoah.agent.plist"),
    )?;

    let endpoint = home.0.join("service.json");
    super::welcome_service::start(&home.0, &endpoint)?;

    let driver = build_driver(&home.0)?;
    let run_case = |name: &str| {
        let app = mac::Mac::launch(&home.0)?;
        app.check_and_quit(&driver, name, path)
    };

    let welcome = run_case("welcome");
    let legacy = run_case("legacy_link");

    let creations = super::create_attempts::start(&home.0, &endpoint)?;
    run_case("save_key")?;
    let clipboard = std::process::Command::new("/usr/bin/pbpaste").output()?;
    creations.check(clipboard);

    super::join_service::start(&home.0, &endpoint)?;
    run_case("join_workspace")?;

    for access in [MemberAccess::Tool, MemberAccess::NoRoles] {
        member_service::start(&home.0, &endpoint, access, "Studio Mac")?;
        run_case(access.gallery_state())?;
    }

    welcome.and(legacy)
}
