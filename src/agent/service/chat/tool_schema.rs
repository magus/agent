use crate::devices::tool_list;
use crate::protocol::ToolName;
use serde_json::{Value, json};

pub(super) fn tool_schema() -> Value {
    let mut search: Value =
        serde_json::from_str(include_str!("search.json")).expect("valid search schema");
    search["name"] = json!(ToolName::Search);
    let mut schema = vec![
        search,
        json!({"type":"function","name":ToolName::ShowButtons,"description":"Ask the user a question with clickable answer buttons. Call this tool alone. The selected label returns as the tool response.",
         "strict":true,"parameters":{"type":"object","properties":{"question":{"type":"string"},"buttons":{"type":"array","items":{"type":"string"}}},
         "required":["question","buttons"],"additionalProperties":false}}),
        json!({"type":"function", "name":ToolName::ShowDesktopPermissions, "description":"Offer a button in chat to open Agent’s Desktop Permissions window on the named Mac. The user must click the button.",
         "strict":true, "parameters":{"type":"object", "properties":{"device_id":{"type":"string"}},
         "required":["device_id"], "additionalProperties":false}}),
    ];
    for tool in tool_list() {
        // The instructions already list the devices.
        if tool.name == ToolName::State {
            continue;
        }
        // Strict mode would make every field required, including timeout_ms.
        schema.push(json!({
            "type": "function",
            "name": tool.name,
            "description": tool.description,
            "strict": false,
            "parameters": tool.parameters
        }));
    }
    Value::Array(schema)
}
