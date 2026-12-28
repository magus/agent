use super::test_client::TestClient;
use crate::devices::{ToolStatus, tool_list};
use crate::protocol::ToolName;
use crate::service::workspace_service::WorkspaceService;
use axum::http::StatusCode;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;

/// Codex and Claude Code both accept this version.
const PROTOCOL_VERSION: &str = "2025-06-18";

/// Answers one Model Context Protocol message at a time and keeps no session.
pub(super) struct McpServer {
    pub service: Arc<WorkspaceService>,
    pub test_client: PathBuf,
}

pub(super) struct McpRequest {
    /// Browsers name the page that sends a request. No page may use this address.
    pub from_web_page: bool,
    pub token: Option<String>,
    pub body: Vec<u8>,
}

/// Notifications get a status without a body.
pub(super) type McpAnswer = (StatusCode, Option<Value>);

impl McpServer {
    pub fn answer(&self, request: McpRequest) -> McpAnswer {
        if request.from_web_page {
            return (StatusCode::FORBIDDEN, None);
        }
        let token = request.token.unwrap_or_default();
        let Some(client) = TestClient::with_token(&self.test_client, &token) else {
            return (StatusCode::UNAUTHORIZED, None);
        };
        let Ok(message) = serde_json::from_slice::<Value>(&request.body) else {
            let error = error_reply(&Value::Null, -32700, "This is not JSON.");
            return (StatusCode::BAD_REQUEST, Some(error));
        };
        let Some(id) = message.get("id") else {
            return (StatusCode::ACCEPTED, None);
        };

        let result = match message["method"].as_str().unwrap_or_default() {
            "initialize" => json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "agent", "version": env!("CARGO_PKG_VERSION")}
            }),
            "ping" => json!({}),
            "tools/list" => json!({"tools": tool_descriptions()}),
            "tools/call" => self.call_tool(&client, &message["params"]),
            _ => {
                let error = error_reply(id, -32601, "Unknown method.");
                return (StatusCode::NOT_FOUND, Some(error));
            }
        };
        let reply = json!({"jsonrpc": "2.0", "id": id, "result": result});
        (StatusCode::OK, Some(reply))
    }

    fn call_tool(&self, client: &TestClient, params: &Value) -> Value {
        let Some(workspace) = self.service.workspace_tools(&client.workspace_id) else {
            return tool_result(json!({"error": "This workspace is gone."}), None, true);
        };
        let caller = client.caller(&self.test_client);
        let arguments = params["arguments"].clone();
        match ToolName::from_value(&params["name"]) {
            Some(ToolName::State) => {
                let state = workspace.tools.state(&caller, &workspace.name);
                tool_result(state, None, false)
            }
            Some(name) => {
                let outcome = workspace.tools.call(&caller, name, arguments);
                let failed = outcome.reply.status == ToolStatus::Failed;
                tool_result(outcome.json(), outcome.screenshot, failed)
            }
            None => tool_result(json!({"error": "Unknown tool."}), None, true),
        }
    }
}

fn tool_descriptions() -> Vec<Value> {
    let mut list = Vec::new();
    for tool in tool_list() {
        let read_only = matches!(tool.name, ToolName::State | ToolName::Check);
        list.push(json!({
            "name": tool.name,
            "description": tool.description,
            "inputSchema": tool.parameters,
            // A resent call has the same handle, so it never runs twice.
            "annotations": {"readOnlyHint": read_only, "idempotentHint": true}
        }));
    }
    list
}

fn tool_result(output: Value, image: Option<Vec<u8>>, failed: bool) -> Value {
    let mut content = vec![json!({"type": "text", "text": output.to_string()})];
    if let Some(image) = image {
        let data = STANDARD.encode(image);
        content.push(json!({"type": "image", "data": data, "mimeType": "image/jpeg"}));
    }
    json!({"content": content, "isError": failed})
}

fn error_reply(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}
