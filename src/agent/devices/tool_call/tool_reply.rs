use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What every tool call returns, in Agent's own chats and to outside clients.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct ToolReply {
    pub status: ToolStatus,
    /// A running command shows its output so far. Null when there is nothing to show.
    pub output: Value,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ToolStatus {
    Running,
    /// The work ended. A command can still have a nonzero exit code.
    Completed,
    /// The work could not run.
    Failed,
    Cancelled,
    TimedOut,
    /// The work started, and nobody knows how it ended.
    Interrupted,
}

impl ToolReply {
    pub fn running() -> Self {
        Self {
            status: ToolStatus::Running,
            output: Value::Null,
            error: None,
        }
    }

    pub fn completed(output: Value) -> Self {
        Self {
            status: ToolStatus::Completed,
            output,
            error: None,
        }
    }

    pub fn failed(error: impl ToString) -> Self {
        Self::without_output(ToolStatus::Failed, error)
    }

    pub fn interrupted(error: impl ToString) -> Self {
        Self::without_output(ToolStatus::Interrupted, error)
    }

    pub fn without_output(status: ToolStatus, error: impl ToString) -> Self {
        Self {
            status,
            output: Value::Null,
            error: Some(error.to_string()),
        }
    }

    pub fn finished(&self) -> bool {
        self.status != ToolStatus::Running
    }
}

impl std::fmt::Display for ToolStatus {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.serialize(formatter)
    }
}
