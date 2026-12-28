use crate::devices::tool_call::ToolReply;
use serde_json::{Value, json};

/// The reply to one tool call, with the screenshot when there is one.
pub(crate) struct ToolOutcome {
    pub handle: Value,
    pub reply: ToolReply,
    pub screenshot: Option<Vec<u8>>,
}

impl ToolOutcome {
    pub fn json(&self) -> Value {
        json!({
            "handle": self.handle,
            "status": self.reply.status,
            "output": self.reply.output,
            "error": self.reply.error
        })
    }
}

impl From<ToolReply> for ToolOutcome {
    fn from(reply: ToolReply) -> Self {
        Self {
            handle: Value::Null,
            reply,
            screenshot: None,
        }
    }
}
