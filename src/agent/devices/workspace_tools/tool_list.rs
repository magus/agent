use crate::protocol::ToolName;
use serde_json::{Value, json};

pub(super) const COMPUTER_OPERATIONS: [&str; 7] = [
    "capture",
    "windows",
    "show_dock",
    "click",
    "drag",
    "keys",
    "paste",
];

/// How a tool is described to a model.
pub(crate) struct ToolDefinition {
    pub name: ToolName,
    pub description: &'static str,
    pub parameters: Value,
}

/// The same tools for Agent's chats and for outside clients.
pub(crate) fn tool_list() -> Vec<ToolDefinition> {
    let handle = json!({"type":"string", "description":
        "A new UUID for each call. The same handle with the same request returns the existing work and never runs it again."});
    let earlier_handle = json!({"type":"string", "description":"The handle of the earlier call."});
    let device = json!({"type":"string", "description":"A device ID or name."});
    let wait_ms = json!({"type":"integer", "minimum":0, "maximum":50000, "description":
        "How long to wait for the work to end. 0 returns at once. The work continues after that."});
    let endpoint = object(
        json!({
            "device": device,
            "path": {"type":"string", "description":"The absolute path of the exact file or folder."}
        }),
        &["device", "path"],
    );

    vec![
        ToolDefinition {
            name: ToolName::State,
            description: "List the workspace's devices, whether each is online, and the tools it offers now.",
            parameters: object(json!({}), &[]),
        },
        ToolDefinition {
            name: ToolName::Shell,
            description: "Run a zsh command on a Mac. Returns {handle, status, output, error}. \
                Status is running, completed, failed, cancelled, timed_out or interrupted. \
                Completed means the command ended, whatever its exit code. Failed means it could not run. \
                Interrupted means nobody knows how it ended, so check its effects before repeating it. \
                Output is {exit_code, stdout, stderr, truncated}, with the last 20,000 characters of each stream. \
                While running, it holds the output so far. Use check to wait longer.",
            parameters: object(
                json!({
                    "handle": handle,
                    "device": device,
                    "command": {"type":"string"},
                    "cwd": {"type":"string", "description":"An absolute folder path. Use / when unknown."},
                    "wait_ms": wait_ms,
                    "timeout_ms": {"type":"integer", "minimum":1, "maximum":86400000,
                        "description":"Stops the command after this time. Leave it out for no limit."}
                }),
                &["handle", "device", "command", "cwd", "wait_ms"],
            ),
        },
        ToolDefinition {
            name: ToolName::Computer,
            description: include_str!("computer_actions.txt").trim_end(),
            parameters: object(
                json!({"handle": handle, "device": device, "action": computer_action()}),
                &["handle", "device", "action"],
            ),
        },
        ToolDefinition {
            name: ToolName::Copy,
            description: "Copy a file or folder within a Mac or between Macs. Both paths name the exact item. \
                The copy appears only once it is complete. Output is {path, size, file_count, sha256}. \
                Set overwrite only when the user wants the existing item replaced.",
            parameters: object(
                json!({
                    "handle": handle,
                    "source": endpoint,
                    "destination": endpoint,
                    "overwrite": {"type":"boolean"},
                    "wait_ms": wait_ms
                }),
                &["handle", "source", "destination", "overwrite", "wait_ms"],
            ),
        },
        ToolDefinition {
            name: ToolName::Check,
            description: "Get the status and output of an earlier call, waiting up to wait_ms for it to end.",
            parameters: object(
                json!({"handle": earlier_handle, "wait_ms": wait_ms}),
                &["handle", "wait_ms"],
            ),
        },
        ToolDefinition {
            name: ToolName::Cancel,
            description: "Stop an earlier command or copy. It cannot undo what already happened.",
            parameters: object(json!({"handle": earlier_handle}), &["handle"]),
        },
    ]
}

fn computer_action() -> Value {
    let integer = || json!({"type":"integer"});
    let number = || json!({"type":"number"});
    let point = object(json!({"x": number(), "y": number()}), &["x", "y"]);
    let key = object(json!({"code": integer(), "flags": integer()}), &["code"]);
    object(
        json!({
            "operation": {"type":"string", "enum":COMPUTER_OPERATIONS},
            "window_id": integer(),
            "x": number(),
            "y": number(),
            "expected_window_id": integer(),
            "waypoint_list": {"type":"array", "items": point},
            "end_x": number(),
            "end_y": number(),
            "key_list": {"type":"array", "items": key},
            "text": {"type":"string"}
        }),
        &["operation"],
    )
}

fn object(properties: Value, required: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false
    })
}
