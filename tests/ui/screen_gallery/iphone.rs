use super::{compare, mock_service, workspace};
use crate::protocol::Target;
use serde_json::{Value, json};
use std::{fs, io, path::Path};

#[test]
fn gallery() -> io::Result<()> {
    let selected = std::env::var("AGENT_GALLERY_SCREEN").ok();
    let method = match selected.as_deref() {
        None => None,
        Some("linked_devices") => Some("test_linked_devices"),
        Some("workspace") => Some("test_workspace"),
        Some("conversation") => Some("test_conversation"),
        Some("conversation_settings") => Some("test_conversation_settings"),
        Some("devices") => Some("test_devices"),
        Some("chatgpt") => Some("test_chatgpt"),
        Some("conversation_json") => Some("test_conversation_json"),
        Some("onboarding" | "startup" | "markdown" | "composer") => None,
        Some("desktop_permissions") => return Ok(()),
        Some(other) => return Err(io::Error::other(format!("Unknown gallery screen: {other}"))),
    };
    let simulator = super::super::simulator::Simulator::new("Gallery");
    simulator.set_gallery_appearance();
    let home = simulator.home("com.iamnoah.agent");
    mock_service::start_with_workspace(
        &home,
        super::conversation::saved,
        super::conversation::respond,
        Some(workspace::fixture(reply)),
    )?;
    let selection = home.join("Library/Application Support/Agent/client/selection.json");
    fs::copy(&selection, home.join("gallery-selection.json"))?;
    let mut captured = true;
    let scoped_launch = matches!(
        selected.as_deref(),
        Some("onboarding" | "startup" | "markdown" | "composer")
    );
    if !scoped_launch {
        captured = simulator.check("Gallery", method);
        simulator.stop();
    }
    let fixtures = [
        (
            "markdown",
            "MarkdownScreens",
            super::markdown::message as fn(&Target) -> _,
        ),
        ("composer", "ComposerScreens", super::conversation::empty),
    ];
    for (screen, class, view) in fixtures {
        if selected.as_deref().is_some_and(|name| name != screen) {
            continue;
        }
        let fixture_home = home.join(screen);
        mock_service::start_with_workspace(
            &fixture_home,
            view,
            super::conversation::respond,
            Some(workspace::fixture(reply)),
        )?;
        fs::copy(fixture_home.join("service.json"), home.join("service.json"))?;
        fs::copy(
            fixture_home.join("Library/Application Support/Agent/client/selection.json"),
            &selection,
        )?;
        simulator.launch();
        captured &= simulator.check(class, None);
        simulator.stop();
    }
    if selected.is_none() || selected.as_deref() == Some("onboarding") {
        let fresh = home.join("fresh");
        mock_service::start_with_workspace(
            &fresh,
            |_| Default::default(),
            |_| Ok(None),
            Some(workspace::fixture(workspace::fresh)),
        )?;
        fs::copy(fresh.join("service.json"), home.join("service.json"))?;
        fs::remove_file(&selection)?;
        simulator.launch();
        captured &= simulator.check("LaunchScreens", Some("test_onboarding"));
        simulator.stop();
    }
    if selected.is_none() || selected.as_deref() == Some("startup") {
        fs::write(selection, "invalid selection")?;
        simulator.launch();
        captured &= simulator.check("LaunchScreens", Some("test_startup"));
    }

    let docs = simulator
        .home("com.iamnoah.agent.layout-tests.xctrunner")
        .join("Documents/gallery");
    let mut failures = missing_reference_captures(
        Path::new("tests/ui/screen_gallery/references/iphone"),
        &docs,
        selected.as_deref(),
    )?;
    let mut count = 0;
    for group in fs::read_dir(docs)? {
        let group = group?;
        let screen = group.file_name();
        let screen = screen.to_str().unwrap();
        let dest = Path::new("target/screen-gallery/iphone").join(screen);
        fs::create_dir_all(&dest)?;
        for capture in fs::read_dir(group.path())? {
            let file = capture?.path();
            count += 1;
            fs::copy(&file, dest.join(file.file_name().unwrap()))?;
            let state = file.file_stem().unwrap().to_str().unwrap();
            if compare("iphone", screen, state).is_err() {
                failures.push(format!("{screen}/{state}"));
            }
        }
    }
    assert!(captured, "iPhone capture failed");
    assert!(count > 0, "No iPhone captures");
    assert!(failures.is_empty(), "Changed snapshots: {failures:?}");
    Ok(())
}

fn missing_reference_captures(
    references: &Path,
    captures: &Path,
    selected: Option<&str>,
) -> io::Result<Vec<String>> {
    let mut missing = Vec::new();
    for group in fs::read_dir(references)? {
        let group = group?;
        let screen = group.file_name();
        if selected.is_some_and(|name| screen != name) {
            continue;
        }
        for reference in fs::read_dir(group.path())? {
            let state = reference?.file_name();
            let capture = captures.join(&screen).join(&state);
            if !capture.is_file() {
                let screen = screen.to_str().unwrap();
                let name = Path::new(&state).file_stem().unwrap().to_str().unwrap();
                super::gallery_index::record(
                    "iphone",
                    screen,
                    name,
                    super::gallery_index::Status::MissingCapture,
                )?;
                missing.push(format!("Missing capture: {screen}/{name}"));
            }
        }
    }
    Ok(missing)
}

fn reply(sender: &Target, request: &Value) -> Option<Value> {
    // Keep the invite lookup pending through the initial sheet presentation.
    // A fast lookup can resolve before iOS has installed the compact detent.
    if request["workspace_action"] == "link_status" && request["workspace_id"] == workspace::PENDING
    {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }

    if request["workspace_action"] != "access" {
        return workspace::reply(sender, request);
    }
    let mut grants = json!({sender.id.clone(): {"admin":true,"tool":false}});
    let mut names = json!({});
    if request["workspace_id"] == workspace::FIRST {
        grants["000-mini"] = json!({"admin":false,"tool":true});
        names["000-mini"] = json!("Mac mini");
        grants["001-studio"] = json!({"admin":true,"tool":true});
        names["001-studio"] = json!("Mac Studio");
    }
    Some(json!({"access_by_device":grants,"name_by_device":names}))
}
