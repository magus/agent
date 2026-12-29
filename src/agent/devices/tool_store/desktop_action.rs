use super::desktop_helper::{DesktopHelper, HelperError};
use crate::devices::computer_permissions;
use crate::devices::tool_call::{RunningCall, ToolReply, ToolStatus};
use serde_json::{Value, json};
use std::io;
use std::path::{Path, PathBuf};

/// Sends one screenshot or input request to Agent's desktop helper.
pub(super) fn send_action(
    helper: &DesktopHelper,
    device_id: &str,
    action: &Value,
    call: &RunningCall,
) -> ToolReply {
    // The running helper can keep an old permission result after revocation.
    // Ask a fresh process before sending any action.
    if let Err(reason) = computer_permissions::check(&helper.executable, &helper.runtime_dir) {
        return ToolReply::failed(reason);
    }
    let error = match helper.send(action, || call.cancelled()) {
        Ok(answer) if answer["ok"] == true => {
            return match desktop_output(&helper.runtime_dir, device_id, &answer["result"]) {
                Ok(output) => ToolReply::completed(output),
                Err(error) => ToolReply {
                    error: Some(format!("The screenshot is unavailable: {error}")),
                    ..ToolReply::completed(Value::Null)
                },
            };
        }
        Ok(answer) => {
            let error = answer["error"].as_str();
            error.unwrap_or("The desktop action failed.").to_owned()
        }
        Err(HelperError::Cancelled) => {
            let error = "Cancelled before it was sent.";
            return ToolReply::without_output(ToolStatus::Cancelled, error);
        }
        Err(HelperError::NotStarted(error)) => {
            return ToolReply::failed(format!(
                "Computer use is unavailable because Agent could not start its desktop helper \
                 ({error}). Quit and reopen Agent on this Mac."
            ));
        }
        Err(HelperError::NoAnswer(error)) => error.to_string(),
    };
    if matches!(action["operation"].as_str(), Some("capture" | "windows")) {
        return ToolReply::failed(error);
    }
    // The helper does not say whether it had already sent the input.
    ToolReply::interrupted(format!(
        "{error}. The action may have happened. Capture the desktop before trying again."
    ))
}

fn desktop_output(runtime_dir: &Path, device_id: &str, result: &Value) -> io::Result<Value> {
    let mut output = json!({"capture": result["capture"], "locked": result["locked"]});
    if let Some(path) = result["capture"]["path"].as_str() {
        let path = PathBuf::from(path).canonicalize()?;
        if !path.starts_with(runtime_dir.canonicalize()?) {
            return Err(io::Error::other("it is outside the runtime directory"));
        }
        let capture = output["capture"].as_object_mut().unwrap();
        capture.remove("path");
        // A copy can fetch the same image later.
        capture.insert("file".into(), json!({"device": device_id, "path": path}));
    }
    // Listing windows takes no screenshot.
    if !result["window_list"].is_null() {
        output["window_list"] = result["window_list"].clone();
    }
    Ok(output)
}
