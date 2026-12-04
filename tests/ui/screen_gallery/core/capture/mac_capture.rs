use super::{
    compare, conversation, desktop_lock, gallery_index, mac, mock_workspace_service,
    read_formatted_markdown as markdown,
};
use std::{fs, io, path::Path};

pub(super) fn mac_capture(
    screen: &str,
    state: &str,
    fixture: mock_workspace_service::WorkspaceFixture,
    steps: &[&str],
) -> io::Result<()> {
    if std::env::var("AGENT_GALLERY_SCREEN")
        .is_ok_and(|selected| selected != screen.rsplit('/').next().unwrap())
    {
        return Ok(());
    }
    let variant = match capture_window(screen, state, fixture, steps) {
        Ok(variant) => variant,
        Err(error) => {
            gallery_index::record(
                "macos",
                screen,
                state,
                gallery_index::Status::MissingCapture,
                None,
            )?;
            return Err(error);
        }
    };
    compare("macos", screen, state, variant)
}

fn capture_window(
    screen: &str,
    state: &str,
    fixture: mock_workspace_service::WorkspaceFixture,
    steps: &[&str],
) -> io::Result<Option<&'static str>> {
    let _desktop = desktop_lock::exclusive_desktop();
    let home = mac::Home::new()?;
    mock_workspace_service::start_with_workspace(
        &home.0,
        match screen {
            "conversations/write_a_message" => conversation::empty,
            "conversations/read_formatted_markdown" => markdown::message,
            _ => conversation::saved,
        },
        conversation::respond,
        Some(fixture),
    )?;
    let selection = home
        .0
        .join("Library/Application Support/Agent/client/selection.json");
    match state {
        "first_launch" => fs::remove_file(selection)?,
        "startup_error" => fs::write(selection, "invalid selection")?,
        _ => {}
    }
    let preferences = home.0.join("Library/Preferences");
    fs::create_dir_all(&preferences)?;
    fs::copy(
        "tests/ui/screen_gallery/core/capture/macos.plist",
        preferences.join("com.iamnoah.agent.plist"),
    )?;

    let screenshot = home.0.join(format!("{state}.png"));
    let mac = mac::Mac::launch(home)?;
    let capture_dir = Path::new("target/screen-gallery").join(screen).join(state);
    fs::create_dir_all(&capture_dir)?;
    let image = capture_dir.join("macos.png");
    let ready = match state {
        "first_launch" => "Create workspace",
        "startup_error" => "Try Again",
        _ => "Example chat",
    };
    let mut args = vec!["gallery", screenshot.to_str().unwrap(), ready];
    args.extend_from_slice(steps);
    mac.check(&args)?;
    let background = screenshot.with_extension("png.background").exists();
    let srgb = screenshot.with_extension("png.srgb").exists();
    let three_lines = screenshot.with_extension("png.three_lines").is_file();
    fs::copy(screenshot, image)?;

    if three_lines {
        return Ok(Some(if srgb {
            "three_lines_srgb"
        } else {
            "three_lines"
        }));
    }

    if srgb {
        let variant = if background {
            "background_srgb"
        } else {
            "srgb"
        };
        let reference = Path::new("tests/ui/screen_gallery/screens")
            .join(screen)
            .join(state)
            .join(format!("macos.{variant}.png"));
        if reference.is_file() {
            return Ok(Some(variant));
        }
    }
    Ok(background.then_some("background"))
}
