use super::desktop_action::act;
use super::{Tool, ToolStore};
use crate::core::temp_dir::TempDir;
use crate::devices::tool_call::{ToolReply, ToolStatus};
use serde_json::json;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn run(store: &Arc<ToolStore>, tool: Tool) -> ToolReply {
    let id = crate::devices::tool_call::call_id(&[], &uuid::Uuid::new_v4().to_string());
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

#[test]
fn input_that_may_have_happened_is_not_reported_as_failed() {
    let directory = TempDir::new().unwrap();
    let listener = UnixListener::bind(directory.0.join("agent.sock")).unwrap();
    std::thread::spawn(move || {
        for desktop in listener.incoming() {
            let mut desktop = desktop.unwrap();
            let mut request = String::new();
            BufReader::new(&desktop).read_line(&mut request).unwrap();
            let answer = "{\"ok\":false,\"error\":\"No screenshot\"}\n";
            desktop.write_all(answer.as_bytes()).unwrap();
        }
    });
    let act = |operation: &str| act(&directory.0, "local", &json!({"operation": operation}));

    let click = act("click");
    assert_eq!(click.status, ToolStatus::Interrupted);
    assert!(
        click
            .error
            .unwrap()
            .starts_with("No screenshot. The action may have happened.")
    );
    assert_eq!(act("capture").status, ToolStatus::Failed);
}

#[test]
fn unavailable_permission_probe_blocks_dispatch_despite_cached_grants() {
    let executable = std::env::current_exe().unwrap();
    assert!(
        !executable
            .parent()
            .unwrap()
            .join("desktop_service")
            .exists()
    );

    let directory = TempDir::new().unwrap();
    let store = ToolStore::new(directory.0.clone(), "local".into());
    *store.computer_permissions.lock().unwrap() = Some((Instant::now(), Ok(())));

    let listener = UnixListener::bind(directory.0.join("agent.sock")).unwrap();
    listener.set_nonblocking(true).unwrap();

    let action = json!({"operation": "capture"});
    let reply = run(&store, Tool::Computer { action });
    assert_eq!(reply.status, ToolStatus::Failed);
    let error = reply.error.unwrap();
    assert!(
        error.starts_with(
            "Computer use is unavailable because Agent could not check desktop permissions"
        ),
        "{error}"
    );
    assert!(
        error.contains("Make sure Agent.app is installed and open"),
        "{error}"
    );
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
}
