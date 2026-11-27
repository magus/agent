use super::*;
use std::os::unix::net::UnixListener;

#[test]
fn device_commands_use_protocol_tool_names() {
    use crate::protocol::ToolName;

    let shell = Tool::Shell {
        command: "pwd".into(),
        cwd: "/".into(),
        timeout_seconds: 10,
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
fn unavailable_permission_probe_blocks_dispatch_despite_cached_grants() {
    let executable = std::env::current_exe().unwrap();
    assert!(
        !executable
            .parent()
            .unwrap()
            .join("desktop_service")
            .exists()
    );

    let directory =
        PathBuf::from(".scratch/2026-11-11-12-42-native-ui").join(uuid::Uuid::new_v4().to_string());
    let store = ToolStore::load(directory.clone(), "local".into()).unwrap();
    *store.computer_permissions.lock().unwrap() = Some((Instant::now(), Ok(())));

    let listener = UnixListener::bind(directory.join("agent.sock")).unwrap();
    listener.set_nonblocking(true).unwrap();

    let result = store.execute(
        Tool::Computer {
            action: json!({"operation": "capture"}),
        },
        &AtomicBool::new(false),
    );

    let error = result.unwrap_err().to_string();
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

    drop(listener);
    fs::remove_dir_all(directory).unwrap();
}
