use super::mcp_server::{McpAnswer, McpRequest, McpServer};
use crate::core::temp_dir::TempDir;
use crate::devices::{DeviceService, LinkedMac, device_with_kind};
use crate::protocol::Target;
use crate::service::workspace_service::WorkspaceService;
use axum::http::StatusCode;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::sync::Arc;
use uuid::Uuid;

const TOKEN: &str = "test-token";

/// A workspace with two connected Macs, and a client that may use the first.
struct Setup {
    server: McpServer,
    mac: LinkedMac,
    other_mac: LinkedMac,
    workspace: String,
    directory: TempDir,
}

impl Setup {
    fn new() -> Self {
        let directory = TempDir::new().unwrap();
        let host = DeviceService::test_service("Test service");
        let service = Arc::new(WorkspaceService::load(&directory.0, host.clone()).unwrap());
        let handler = service.clone();
        *host.service_handler.lock().unwrap() = Some(Arc::new(move |sender, request| {
            handler.handle(sender, request)
        }));

        let workspace = Uuid::new_v4().to_string();
        let macs = ["Studio Mac", "Private Mac"].map(|name| device_with_kind(name, true));
        let create = json!({
            "workspace_action": "create", "workspace_id": workspace,
            "recovery_verifier": format!("{:x}", Sha256::digest("key"))
        });
        service.handle(admin(), create).unwrap();
        for mac in &macs {
            let join = json!({
                "workspace_action": "link_with_key", "secret_key": "key",
                "access": {"admin": false, "tool": true}
            });
            service.handle(mac.local_target(), join).unwrap();
        }
        let [mac, other_mac] = macs.map(|mac| LinkedMac::new(mac, host.clone()));

        let test_client = directory.0.join("test_client.json");
        let client = json!({
            "token_hash": format!("{:x}", Sha256::digest(TOKEN)),
            "workspace_id": workspace, "device_id": mac.id()
        });
        fs::write(&test_client, client.to_string()).unwrap();
        Self {
            server: McpServer {
                service,
                test_client,
            },
            mac,
            other_mac,
            workspace,
            directory,
        }
    }

    fn send(&self, body: Value) -> McpAnswer {
        self.server.answer(McpRequest {
            from_web_page: false,
            token: Some(TOKEN.into()),
            body: body.to_string().into_bytes(),
        })
    }

    fn result(&self, method: &str, params: Value) -> Value {
        let request = json!({"jsonrpc": "2.0", "id": 7, "method": method, "params": params});
        let (status, reply) = self.send(request);
        assert_eq!(status, StatusCode::OK);
        let mut reply = reply.unwrap();
        assert_eq!(reply["id"], 7);
        reply["result"].take()
    }

    /// The JSON text inside a tool's reply, and whether it is an error.
    fn call(&self, name: &str, arguments: Value) -> (Value, bool) {
        let params = json!({"name": name, "arguments": arguments});
        let result = self.result("tools/call", params);
        let text = result["content"][0]["text"].as_str().unwrap();
        let failed = result["isError"].as_bool().unwrap();
        (serde_json::from_str(text).unwrap(), failed)
    }

    fn shell(&self, device: &str, command: &str) -> (Value, bool) {
        let arguments = json!({
            "handle": Uuid::new_v4().to_string(), "device": device, "command": command,
            "cwd": self.directory.0, "wait_ms": 20_000
        });
        self.call("shell", arguments)
    }
}

fn admin() -> Target {
    Target {
        id: "admin".into(),
        name: "Admin".into(),
    }
}

#[test]
fn a_client_uses_only_its_own_mac() {
    let setup = Setup::new();
    let started = setup.result("initialize", json!({"protocolVersion": "2025-11-25"}));
    assert_eq!(started["protocolVersion"], "2025-06-18");
    let initialized = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    assert_eq!(setup.send(initialized).0, StatusCode::ACCEPTED);

    let tools = setup.result("tools/list", json!({}));
    let tools = tools["tools"].as_array().unwrap();
    let names: Vec<_> = tools.iter().map(|tool| tool["name"].as_str()).collect();
    let expected = ["state", "shell", "computer", "copy", "check", "cancel"];
    assert_eq!(names, expected.map(Some));
    for tool in tools {
        // Claude Code cuts longer descriptions.
        assert!(tool["description"].as_str().unwrap().len() < 2048);
    }

    let (state, _) = setup.call("state", json!({}));
    let device_list = state["device_list"].as_array().unwrap();
    assert_eq!(device_list.len(), 1);
    assert_eq!(device_list[0]["name"], "Studio Mac");
    assert_eq!(device_list[0]["online"], true);

    let (reply, failed) = setup.shell("Studio Mac", "printf hello; exit 4");
    assert!(!failed);
    assert_eq!(reply["status"], "completed");
    assert_eq!(reply["output"]["stdout"], "hello");
    assert_eq!(reply["output"]["exit_code"], 4);

    for device in [setup.other_mac.id().as_str(), "Private Mac", "local"] {
        let (reply, failed) = setup.shell(device, "printf x >> runs");
        assert!(failed);
        assert_eq!(reply["status"], "failed");
    }
    assert!(!setup.directory.0.join("runs").exists());
}

#[test]
fn requests_without_the_token_or_from_a_web_page_are_refused() {
    let setup = Setup::new();
    let send = |from_web_page, token: Option<&str>| {
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"});
        let request = McpRequest {
            from_web_page,
            token: token.map(Into::into),
            body: body.to_string().into_bytes(),
        };
        setup.server.answer(request).0
    };
    assert_eq!(send(false, Some(TOKEN)), StatusCode::OK);
    assert_eq!(send(false, None), StatusCode::UNAUTHORIZED);
    assert_eq!(send(false, Some("another")), StatusCode::UNAUTHORIZED);
    assert_eq!(send(true, Some(TOKEN)), StatusCode::FORBIDDEN);

    fs::remove_file(&setup.server.test_client).unwrap();
    assert_eq!(send(false, Some(TOKEN)), StatusCode::UNAUTHORIZED);
}

#[test]
fn removing_tool_access_disconnects_the_mac_and_ends_the_clients_use() {
    let setup = Setup::new();
    let remove = json!({
        "workspace_action": "remove_access", "workspace_id": setup.workspace,
        "device_id": setup.mac.id(), "access": {"admin": false, "tool": true}
    });
    setup.server.service.handle(admin(), remove).unwrap();
    assert!(!setup.mac.is_connected());
    assert!(setup.other_mac.is_connected());

    let (state, _) = setup.call("state", json!({}));
    assert_eq!(state["device_list"], json!([]));
    let (_, failed) = setup.shell("Studio Mac", "printf x >> runs");
    assert!(failed);
    assert!(!setup.directory.0.join("runs").exists());

    // The Mac keeps trying, and the service keeps refusing it.
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(!setup.mac.is_connected());
}
