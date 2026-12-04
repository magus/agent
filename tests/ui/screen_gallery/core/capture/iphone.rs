use super::{SECTIONS, compare, gallery_index, mock_workspace_service, workspace};
use crate::protocol::Target;
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, io, path::Path};

#[test]
fn gallery_workspace() -> io::Result<()> {
    gallery(Gallery::Workspace)
}

#[test]
fn gallery_conversations() -> io::Result<()> {
    gallery(Gallery::Conversations)
}

#[derive(Clone, Copy, PartialEq)]
enum Gallery {
    Workspace,
    Conversations,
}

impl Gallery {
    fn for_screen(screen: &str) -> Self {
        match screen {
            "write_a_message"
            | "read_formatted_markdown"
            | "browse_conversations"
            | "inspect_a_tool_result"
            | "conversation_defaults"
            | "conversation_json" => Self::Conversations,
            _ => Self::Workspace,
        }
    }
}

fn gallery(group: Gallery) -> io::Result<()> {
    let selected = std::env::var("AGENT_GALLERY_SCREEN").ok();
    if selected
        .as_deref()
        .is_some_and(|name| Gallery::for_screen(name) != group)
    {
        return Ok(());
    }
    let test_list: &[&str] = match selected.as_deref() {
        None if group == Gallery::Workspace => &["WorkspaceScreens", "LaunchScreens"],
        None => &["ConversationScreens", "MarkdownScreens", "ComposerScreens"],
        Some("linked_devices") => &["WorkspaceScreens/test_linked_devices"],
        Some("set_up_a_workspace") => &["LaunchScreens", "WorkspaceScreens/test_workspace"],
        Some("request_access" | "review_a_request" | "replace_a_secret_key") => {
            &["WorkspaceScreens/test_workspace"]
        }
        Some("browse_conversations" | "inspect_a_tool_result") => {
            &["ConversationScreens/test_conversation"]
        }
        Some("conversation_defaults") => &["ConversationScreens/test_conversation_settings"],
        Some("paired_devices") => &["WorkspaceScreens/test_devices"],
        Some("sign_out") => &["WorkspaceScreens/test_chatgpt"],
        Some("conversation_json") => &["ConversationScreens/test_conversation_json"],
        Some("read_formatted_markdown") => &["MarkdownScreens"],
        Some("write_a_message") => &["ComposerScreens"],
        Some("desktop_permissions") => return Ok(()),
        Some(other) => return Err(io::Error::other(format!("Unknown gallery screen: {other}"))),
    };
    let suite = match group {
        Gallery::Workspace => "WorkspaceGallery",
        Gallery::Conversations => "ConversationGallery",
    };
    let simulator = super::super::simulator::Simulator::new(suite);
    simulator.set_gallery_appearance();
    let home = simulator.home("com.iamnoah.agent");
    mock_workspace_service::start_with_workspace(
        &home,
        super::conversation::saved,
        super::conversation::respond,
        Some(workspace::fixture(reply)),
    )?;
    let selection = home.join("Library/Application Support/Agent/client/selection.json");
    fs::copy(&selection, home.join("gallery-selection.json"))?;
    for (flow, fixture, view) in [
        (
            "read_formatted_markdown",
            "markdown",
            super::read_formatted_markdown::message as fn(&Target) -> _,
        ),
        ("write_a_message", "composer", super::conversation::empty),
    ] {
        if group != Gallery::Conversations || selected.as_deref().is_some_and(|name| name != flow) {
            continue;
        }
        mock_workspace_service::start_with_workspace(
            &home.join(fixture),
            view,
            super::conversation::respond,
            Some(workspace::fixture(reply)),
        )?;
    }
    if group == Gallery::Workspace
        && selected
            .as_deref()
            .is_none_or(|screen| screen == "set_up_a_workspace")
    {
        mock_workspace_service::start_with_workspace(
            &home.join("fresh"),
            |_| Default::default(),
            |_| Ok(None),
            Some(workspace::fixture(workspace::fresh)),
        )?;
    }
    let captured = simulator.check(test_list);

    let docs = simulator
        .home("com.iamnoah.agent.layout-tests.xctrunner")
        .join("Documents/gallery");
    let mut captured_keys = capture_keys(&docs)?;
    let mut failures = Vec::new();
    let mut count = 0;
    for (_, flow_list) in SECTIONS {
        for (flow, _, columns) in *flow_list {
            let check_flow = Gallery::for_screen(flow) == group
                && selected.as_deref().is_none_or(|name| name == *flow);
            for (key, _, _) in columns.iter().flat_map(|column| column.iter()) {
                let present = captured_keys.remove(*key);
                if !check_flow {
                    continue;
                }
                let (screen, state) = key.rsplit_once('/').unwrap();
                if present {
                    count += 1;
                    if let Err(error) = compare_capture(&docs, screen, state) {
                        failures.push(format!("{key}: {error}"));
                    }
                } else {
                    let reference = Path::new("tests/ui/screen_gallery/screens")
                        .join(key)
                        .join("iphone.png");
                    if reference.is_file() {
                        gallery_index::record(
                            "iphone",
                            screen,
                            state,
                            gallery_index::Status::MissingCapture,
                            None,
                        )?;
                        failures.push(format!("Missing capture: {key}"));
                    }
                }
            }
        }
    }
    assert!(
        captured_keys.is_empty(),
        "Unlisted iPhone captures: {captured_keys:?}"
    );
    assert!(captured, "iPhone capture failed");
    assert!(count > 0, "No iPhone captures");
    assert!(failures.is_empty(), "Changed snapshots: {failures:?}");
    Ok(())
}

fn capture_keys(docs: &Path) -> io::Result<BTreeSet<String>> {
    let mut keys = BTreeSet::new();
    for section in fs::read_dir(docs)? {
        for flow in fs::read_dir(section?.path())? {
            for entry in fs::read_dir(flow?.path())? {
                let path = entry?.path();
                if path.extension().is_some_and(|ext| ext == "png") {
                    let key = path.strip_prefix(docs).unwrap().with_extension("");
                    keys.insert(key.to_string_lossy().into_owned());
                }
            }
        }
    }
    Ok(keys)
}

fn compare_capture(docs: &Path, screen: &str, state: &str) -> io::Result<()> {
    let key = Path::new(screen).join(state);
    let file = docs.join(&key).with_extension("png");
    let dest = Path::new("target/screen-gallery").join(key);
    fs::create_dir_all(&dest)?;
    fs::copy(&file, dest.join("iphone.png"))?;

    let variant = file
        .with_extension("png.four_lines")
        .is_file()
        .then_some("four_lines");
    compare("iphone", screen, state, variant)
}

fn reply(sender: &Target, request: &Value) -> Option<Value> {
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
