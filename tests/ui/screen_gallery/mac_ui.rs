use super::mac;
use std::{fs, io, path::Path};

#[test]
fn splash() -> io::Result<()> {
    super::check_splash_capture("macos", capture)
}

fn capture(path: &Path) -> io::Result<()> {
    let home = mac::Home::new()?;
    let preferences = home.0.join("Library/Preferences");
    fs::create_dir_all(&preferences)?;
    fs::copy(
        "tests/ui/screen_gallery/core/capture/macos.plist",
        preferences.join("com.iamnoah.agent.plist"),
    )?;

    super::welcome_service::start(&home.0, &home.0.join("service.json"))?;

    let driver = mac::build_driver(&home)?;
    let first_launch = mac::Mac::launch(&home)?;
    first_launch.check_and_quit(&driver, &["welcome", path.to_str().unwrap()])?;

    let relaunched = mac::Mac::launch(&home)?;
    relaunched.check_and_quit(&driver, &["legacy-link"])
}
