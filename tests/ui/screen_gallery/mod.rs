use super::{desktop, mac_ui, mock_service};
use std::{fs, io, path::Path, process::Command};

mod conversation;
mod iphone;
mod linked_devices;
mod markdown;
mod screens;
mod workspace;

fn mac_capture(
    screen: &str,
    state: &str,
    fixture: mock_service::WorkspaceFixture,
    steps: &[&str],
) -> io::Result<()> {
    if std::env::var("AGENT_GALLERY_SCREEN").is_ok_and(|selected| selected != screen) {
        return Ok(());
    }
    if let Err(error) = capture_window(screen, state, fixture, steps) {
        gallery_index::record(
            "macos",
            screen,
            state,
            gallery_index::Status::MissingCapture,
        )?;
        return Err(error);
    }
    compare("macos", screen, state)
}

fn capture_window(
    screen: &str,
    state: &str,
    fixture: mock_service::WorkspaceFixture,
    steps: &[&str],
) -> io::Result<()> {
    let _desktop = desktop::exclusive_desktop();
    let home = mac_ui::Home::new()?;
    mock_service::start_with_workspace(
        &home.0,
        match screen {
            "composer" => conversation::empty,
            "markdown" => markdown::message,
            _ => conversation::saved,
        },
        conversation::respond,
        Some(fixture),
    )?;
    let selection = home
        .0
        .join("Library/Application Support/Agent/client/selection.json");
    match screen {
        "onboarding" => fs::remove_file(selection)?,
        "startup" => fs::write(selection, "invalid selection")?,
        _ => {}
    }
    let preferences = home.0.join("Library/Preferences");
    fs::create_dir_all(&preferences)?;
    fs::copy(
        "tests/ui/screen_gallery/macos.plist",
        preferences.join("com.iamnoah.agent.plist"),
    )?;

    let screenshot = home.0.join(format!("{state}.png"));
    let mac = mac_ui::Mac::launch(home)?;
    let capture_dir = Path::new("target/screen-gallery/macos").join(screen);
    fs::create_dir_all(&capture_dir)?;
    let image = capture_dir.join(format!("{state}.png"));
    let ready = match screen {
        "onboarding" => "Create workspace",
        "startup" => "Try Again",
        _ => "Example chat",
    };
    let mut args = vec!["gallery", screenshot.to_str().unwrap(), ready];
    args.extend_from_slice(steps);
    mac.check(&args)?;
    fs::copy(screenshot, image)?;
    Ok(())
}

fn compare(platform: &str, screen: &str, state: &str) -> io::Result<()> {
    use std::sync::OnceLock;
    static COMPARATOR: OnceLock<std::path::PathBuf> = OnceLock::new();
    let output = Path::new("target/screen-gallery");
    let binary = COMPARATOR.get_or_init(|| {
        let path = output.join("compare");
        let result = Command::new("swiftc")
            .args(["-O", "tests/ui/screen_gallery/compare.swift", "-o"])
            .arg(&path)
            .status()
            .expect("launch swiftc");
        assert!(result.success(), "Could not build the image comparator");
        path
    });
    let result = Command::new(binary)
        .args([platform, screen, state])
        .status()?;
    let status = if result.success() {
        gallery_index::Status::Matched
    } else {
        gallery_index::Status::Difference
    };
    gallery_index::record(platform, screen, state, status)?;
    if !result.success() {
        return Err(io::Error::other("Snapshot comparison failed"));
    }
    Ok(())
}

mod gallery_index;
