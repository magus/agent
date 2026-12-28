use crate::devices::{ToolOutcome, ToolReply, ToolStatus};
use crate::protocol::ToolName;
use serde_json::Value;

/// Answers a tool call that never started, so the conversation can continue.
pub(super) fn unstarted_output(call: &Value) -> String {
    let message = "Not started. The task stopped before this tool ran.";
    if !matches!(
        ToolName::from_value(&call["name"]),
        Some(
            ToolName::Shell
                | ToolName::Computer
                | ToolName::Copy
                | ToolName::Check
                | ToolName::Cancel
        )
    ) {
        return message.into();
    }
    let arguments = call["arguments"].as_str().unwrap_or_default();
    let arguments: Value = serde_json::from_str(arguments).unwrap_or_default();
    let outcome = ToolOutcome {
        handle: arguments["handle"].clone(),
        reply: ToolReply::without_output(ToolStatus::Cancelled, message),
        screenshot: None,
    };
    outcome.json().to_string()
}
