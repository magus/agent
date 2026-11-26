use crate::protocol::ToolName;
use serde_json::{Value, json};

/// Keep partial job data and distinguish an unavailable measurement from an empty or false one.
pub(super) fn shell_output(mut job: Value) -> String {
    for key in ["id", "owner", "tool"] {
        job.as_object_mut()
            .unwrap()
            .entry(key)
            .or_insert(Value::Null);
    }
    let result = job["result"].as_object_mut().expect("shell result object");
    if result.contains_key("exit_code") {
        result.entry("dispatched").or_insert(json!(true));
    }
    for key in [
        "exit_code",
        "stdout",
        "stderr",
        "stdout_truncated",
        "stderr_truncated",
        "timed_out",
        "error",
        "dispatched",
    ] {
        result.entry(key).or_insert(Value::Null);
    }
    job.to_string()
}

pub(super) fn unsubmitted_output(call: &Value, status: &str, message: &str) -> String {
    if call["name"] != ToolName::Shell.as_str() {
        return message.to_owned();
    }
    let mut tool = call["arguments"]
        .as_str()
        .and_then(|args| serde_json::from_str::<serde_json::Map<String, Value>>(args).ok())
        .unwrap_or_default();
    tool.insert("tool".into(), json!(ToolName::Shell));
    shell_output(json!({
        "tool": tool,
        "status": status,
        "result": {"error": message, "dispatched": false},
    }))
}
