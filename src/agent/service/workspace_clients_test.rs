use super::super::workspace_service::WorkspaceService;
use crate::core::temp_dir::TempDir;
use crate::devices::DeviceService;
use crate::protocol::Target;
use serde_json::json;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

const WORKSPACE: &str = "5a0f4a3e-5b0c-4c55-9a43-0b1d0a4cf9a1";

#[test]
fn only_an_admin_lists_clients_and_expired_requests_are_left_out() {
    let directory = TempDir::new().unwrap();
    let expires_at = now() + 600;
    seed(&directory, expires_at);
    let load = || {
        let device = DeviceService::test_service("Test service");
        WorkspaceService::load(&directory.0, device).unwrap()
    };
    let service = load();

    let list = json!({"workspace_action":"clients","workspace_id":WORKSPACE});
    for outsider in ["member", "stranger"] {
        assert!(service.handle(sender(outsider), list.clone()).is_err());
    }

    let expected = json!({"client_by_id":{
        "build": {"name":"Build", "pairing":null, "last_seen":1_000},
        "deploy": {
            "name":"Deploy",
            "pairing":{"code":"0916","expires_at":expires_at},
            "last_seen":null
        },
        "docs": {"name":"Docs", "pairing":null, "last_seen":null}
    }});
    assert_eq!(
        service.handle(sender("admin"), list.clone()).unwrap(),
        expected
    );

    // Saving another change keeps the clients and the original deadline.
    let rename = json!({"workspace_action":"rename","workspace_id":WORKSPACE,"name":"Studio"});
    service.handle(sender("admin"), rename).unwrap();
    let restarted = load();
    assert_eq!(restarted.handle(sender("admin"), list).unwrap(), expected);
}

fn seed(directory: &TempDir, expires_at: u64) {
    let workspace = json!({
        "name":"Test",
        "secret_key_hash":"a".repeat(64),
        "chatgpt_host_id":"urn:uuid:test",
        "device_by_id":{
            "admin":{"name":"Studio Mac","admin":true,"tool":false},
            "member":{"name":"Test Mac","admin":false,"tool":true}
        },
        "client_by_id":{
            "build":{"name":"Build", "last_seen":1_000},
            "deploy":{"name":"Deploy", "pairing":{"code":"0916","expires_at":expires_at}},
            "docs":{"name":"Docs", "pairing":{"code":"1111","expires_at":now()}}
        }
    });
    let folder = directory.0.join("workspaces").join(WORKSPACE);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("workspace.json"), workspace.to_string()).unwrap();
}

fn sender(id: &str) -> Target {
    Target {
        id: id.into(),
        name: id.into(),
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
