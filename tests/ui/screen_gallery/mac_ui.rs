use super::mac;
use super::member_service::{self, MemberAccess};
use std::{fs, io, path::Path};

#[test]
fn workspace_entry() -> io::Result<()> {
    super::check_entry_captures("macos", capture)
}

fn capture(path: &Path) -> io::Result<()> {
    let home = mac::Home::new()?;
    let preferences = home.0.join("Library/Preferences");
    fs::create_dir_all(&preferences)?;
    fs::copy(
        "tests/ui/screen_gallery/core/capture/macos.plist",
        preferences.join("com.iamnoah.agent.plist"),
    )?;

    let endpoint = home.0.join("service.json");
    super::welcome_service::start(&home.0, &endpoint)?;

    let driver = mac::build_driver(&home)?;
    let welcome = mac::Mac::launch(&home).and_then(|app| {
        app.check_and_quit(
            &driver,
            &["welcome", path.join("agent/splash").to_str().unwrap()],
        )
    });
    let legacy =
        mac::Mac::launch(&home).and_then(|app| app.check_and_quit(&driver, &["legacy-link"]));

    let creations = super::create_attempts::start(&home.0, &endpoint)?;
    let create = mac::Mac::launch(&home)?;
    create.check_and_quit(
        &driver,
        &["save-key", path.join("agent/save_key").to_str().unwrap()],
    )?;
    creations.check(std::process::Command::new("/usr/bin/pbpaste").output()?);
    super::join_service::start(&home.0, &endpoint)?;
    mac::Mac::launch(&home)?.check_and_quit(
        &driver,
        &[
            "join-workspace",
            path.join("agent/join_workspace").to_str().unwrap(),
        ],
    )?;

    for access in [MemberAccess::Tool, MemberAccess::NoRoles] {
        member_service::start(&home.0, &endpoint, access, "Studio Mac")?;

        let state = access.gallery_state();
        let screenshot = path.join("agent/workspace").join(state).join("macos.png");

        let app = mac::Mac::launch(&home)?;
        app.check_and_quit(&driver, &[state, screenshot.to_str().unwrap()])?;
    }

    welcome.and(legacy)
}
