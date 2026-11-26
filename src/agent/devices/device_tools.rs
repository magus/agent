use crate::protocol::ToolName;
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Serialize)]
pub(crate) struct DeviceTools {
    pub(super) tool_list: Vec<ToolName>,
    pub(super) unavailable_tools: Value,
}

impl DeviceTools {
    pub(crate) fn execution_device(computer_status: Result<(), String>) -> Self {
        let mut tool_list = vec![ToolName::Shell, ToolName::Copy];
        let unavailable_tools = match computer_status {
            Ok(()) => {
                tool_list.push(ToolName::Computer);
                json!({})
            }
            Err(reason) => json!({(ToolName::Computer.as_str()): reason}),
        };

        Self {
            tool_list,
            unavailable_tools,
        }
    }
}
