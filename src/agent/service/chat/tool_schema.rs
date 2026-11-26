use crate::protocol::ToolName;
use serde_json::{Value, json};

pub(super) fn tool_schema() -> Value {
    let mut search: Value =
        serde_json::from_str(include_str!("search.json")).expect("valid search schema");
    search["name"] = json!(ToolName::Search);
    let endpoint = json!({"type":"object", "properties":{"device":{"type":"string"},"path":{"type":"string"}},
        "required":["device","path"], "additionalProperties":false});
    json!([
        search,
        {"type":"function","name":ToolName::ShowButtons,"description":"Ask the user a question with clickable answer buttons. Call this tool alone. The selected label returns as the tool response.",
         "strict":true,"parameters":{"type":"object","properties":{"question":{"type":"string"},"buttons":{"type":"array","items":{"type":"string"}}},
         "required":["question","buttons"],"additionalProperties":false}},
        {"type":"function","name":ToolName::Copy,"description":"Copy a file or directory between enabled device IDs, or local for the service transfers folder. Both paths name the exact item. Overwriting requires user intent.",
         "strict":true,"parameters":{"type":"object","properties":{"source":endpoint,"destination":endpoint,"overwrite":{"type":"boolean"}},
         "required":["source","destination","overwrite"],"additionalProperties":false}},
        {"type":"function", "name":ToolName::ShowDesktopPermissions, "description":"Offer a button in chat to open Agent’s Desktop Permissions window on the named Mac. The user must click the button.",
         "strict":true, "parameters":{"type":"object", "properties":{"device_id":{"type":"string"}},
         "required":["device_id"], "additionalProperties":false}},
        {"type":"function", "name":ToolName::Shell, "description":"Run a shell command on an explicitly selected authorized host. Use only for shell tasks, never as a substitute for screenshot-based computer use. Returns JSON text with status, id, owner, tool, and result. Read result.exit_code, stdout, stderr, stdout_truncated, stderr_truncated, and timed_out for process output. result.error gives the failure reason when available. result.dispatched is false for a known pre-dispatch rejection. Unavailable fields are null.",
         "strict":true, "parameters":{"type":"object", "properties":{
             "device_id":{"type":"string"}, "command":{"type":"string"}, "cwd":{"type":"string", "description":"Absolute working directory. Use / when unknown."}, "timeout_seconds":{"type":"integer"}
         }, "required":["device_id","command","cwd","timeout_seconds"], "additionalProperties":false}},
        {"type":"function", "name":ToolName::Computer, "description":"Capture the desktop or send mouse and keyboard input. action_json is a JSON object using the documented computer actions. Always inspect a fresh screenshot before input. Never use accessibility trees or app-specific APIs.",
         "strict":true, "parameters":{"type":"object", "properties":{
             "device_id":{"type":"string"}, "action_json":{"type":"string"}
         }, "required":["device_id","action_json"], "additionalProperties":false}}
    ])
}
