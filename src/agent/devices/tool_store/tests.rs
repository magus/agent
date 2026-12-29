use super::desktop_helper::DesktopHelper;
use super::{Tool, ToolStore};
use crate::core::temp_dir::TempDir;
use crate::devices::tool_call::{ToolReply, ToolStatus, call_id};
use serde_json::json;
use std::fs;
use std::net::Shutdown;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn run(store: &Arc<ToolStore>, tool: Tool) -> ToolReply {
    let id = call_id(&[], &uuid::Uuid::new_v4().to_string());
    store.start(&id, tool).unwrap();
    store.wait(&id, Duration::from_secs(30)).unwrap().unwrap()
}

#[test]
fn device_commands_use_protocol_tool_names() {
    use crate::protocol::ToolName;

    let shell = Tool::Shell {
        command: "pwd".into(),
        cwd: "/".into(),
        timeout_ms: None,
    };
    let computer = Tool::Computer {
        action: json!({"operation": "capture"}),
    };

    for (name, command) in [(ToolName::Shell, shell), (ToolName::Computer, computer)] {
        let encoded = serde_json::to_value(command).unwrap();
        assert_eq!(ToolName::from_value(&encoded["tool"]), Some(name));
    }
}

#[test]
fn a_command_keeps_the_end_of_each_stream_and_stops_at_its_time_limit() {
    let directory = TempDir::new().unwrap();
    let store = ToolStore::new(directory.0.clone(), "local".into());
    let shell = |command: &str, timeout_ms| Tool::Shell {
        command: command.into(),
        cwd: "/".into(),
        timeout_ms,
    };

    // Characters of several bytes must not be cut in half.
    let long = run(&store, shell("printf 'é%.0s' {1..30000}; printf end", None));
    assert_eq!(long.status, ToolStatus::Completed);
    let stdout = long.output["stdout"].as_str().unwrap();
    assert_eq!(stdout, format!("{}end", "é".repeat(19_997)));
    assert_eq!(long.output["truncated"], true);

    let stopped = run(&store, shell("printf partial; sleep 30", Some(500)));
    assert_eq!(stopped.status, ToolStatus::TimedOut);
    assert_eq!(stopped.output["stdout"], "partial");

    // A child in its own session outlives the command and keeps the output open.
    let started = Instant::now();
    let detach = "perl -e 'use POSIX; if (!fork) { POSIX::setsid(); sleep 8 }'; printf ended";
    let detached = run(&store, shell(detach, None));
    assert_eq!(detached.status, ToolStatus::Completed);
    assert_eq!(detached.output["stdout"], "ended");
    assert!(started.elapsed() < Duration::from_secs(6));

    let missing = Tool::Shell {
        command: "true".into(),
        cwd: "/missing-folder".into(),
        timeout_ms: None,
    };
    assert_eq!(run(&store, missing).status, ToolStatus::Failed);
}

/// Stands in for the helper in Agent.app. A click ends it, and any other input gets an error.
const FAKE_HELPER: &str = r#"#!/bin/sh
folder=$(dirname "$0")
if [ "$2" = --permissions ]; then
    cat "$folder/permissions.json"
    exit
fi
echo started >> "$folder/starts.txt"
while read -r action; do
    case $action in
        *click*) exit 1 ;;
        *capture*) echo '{"ok":true,"result":{"capture":{},"locked":false}}' ;;
        *) echo '{"ok":false,"error":"No screenshot"}' ;;
    esac
done
echo ended >> "$folder/starts.txt"
"#;

fn fake_helper(directory: &Path) -> PathBuf {
    let helper = directory.join("helper.sh");
    fs::write(&helper, FAKE_HELPER).unwrap();
    fs::set_permissions(&helper, fs::Permissions::from_mode(0o700)).unwrap();
    helper
}

fn store_with_helper(directory: &Path, accessibility: bool) -> Arc<ToolStore> {
    let helper = fake_helper(directory);
    let permissions = json!({"accessibility": accessibility, "screen_recording": true});
    fs::write(directory.join("permissions.json"), permissions.to_string()).unwrap();
    ToolStore::with_helper(directory.into(), "local".into(), helper)
}

fn act(store: &Arc<ToolStore>, operation: &str) -> ToolReply {
    let action = json!({"operation": operation});
    run(store, Tool::Computer { action })
}

#[test]
fn a_helper_crash_loses_one_action() {
    let directory = TempDir::new().unwrap();
    let store = store_with_helper(&directory.0, true);
    let starts = || fs::read_to_string(directory.0.join("starts.txt")).unwrap();

    let command = Tool::Shell {
        command: "sleep 2; printf finished".into(),
        cwd: "/".into(),
        timeout_ms: None,
    };
    let id = call_id(&[], "command");
    store.start(&id, command).unwrap();

    assert_eq!(act(&store, "capture").status, ToolStatus::Completed);
    assert_eq!(act(&store, "capture").status, ToolStatus::Completed);
    assert_eq!(starts(), "started\n");

    // The helper stops before it answers, so the click may have happened. It is never sent again.
    let click = act(&store, "click");
    assert_eq!(click.status, ToolStatus::Interrupted);
    let error = click.error.unwrap();
    assert!(error.contains("The action may have happened."), "{error}");
    assert_eq!(starts(), "started\n");

    assert_eq!(act(&store, "capture").status, ToolStatus::Completed);
    assert_eq!(starts(), "started\nstarted\n");

    let command = store.wait(&id, Duration::from_secs(30)).unwrap().unwrap();
    assert_eq!(command.output["stdout"], "finished");
}

#[test]
fn input_that_may_have_happened_is_not_reported_as_failed() {
    let directory = TempDir::new().unwrap();
    let store = store_with_helper(&directory.0, true);

    let paste = act(&store, "paste");
    assert_eq!(paste.status, ToolStatus::Interrupted);
    let error = paste.error.unwrap();
    assert!(
        error.starts_with("No screenshot. The action may have happened."),
        "{error}"
    );
    assert_eq!(act(&store, "windows").status, ToolStatus::Failed);
}

#[test]
fn the_helper_stops_with_agent() {
    let directory = TempDir::new().unwrap();
    let helper = DesktopHelper::new(fake_helper(&directory.0), directory.0.clone());

    // Closing Agent's end is all that happens when Agent crashes or is forced to quit.
    let mut running = helper.start().unwrap();
    running.exchange(&json!({"operation": "capture"})).unwrap();
    running.connection.shutdown(Shutdown::Both).unwrap();
    assert!(running.process.wait().unwrap().success());
    let record = fs::read_to_string(directory.0.join("starts.txt")).unwrap();
    assert_eq!(record, "started\nended\n");
}

#[test]
fn a_fresh_permission_check_blocks_dispatch_despite_cached_grants() {
    let directory = TempDir::new().unwrap();
    let store = store_with_helper(&directory.0, false);
    *store.computer_permissions.lock().unwrap() = Some((Instant::now(), Ok(())));

    let reply = act(&store, "capture");
    assert_eq!(reply.status, ToolStatus::Failed);
    let error = reply.error.unwrap();
    assert!(
        error.contains("lacks the Accessibility permission"),
        "{error}"
    );
    assert!(!directory.0.join("starts.txt").exists());

    // Without the helper, permissions are unknown.
    fs::remove_file(directory.0.join("helper.sh")).unwrap();
    let error = act(&store, "capture").error.unwrap();
    assert!(
        error.contains("Make sure Agent.app is installed and open"),
        "{error}"
    );
}
