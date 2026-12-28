use crate::devices::computer_permissions;
use crate::devices::tool_call::{RunningCall, ToolReply, ToolStatus};
use serde_json::{Value, json};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Sends one screenshot or input request to Agent's desktop service on this Mac.
pub(super) fn send_action(
    runtime_dir: &Path,
    device_id: &str,
    action: &Value,
    call: &RunningCall,
) -> ToolReply {
    if call.cancelled() {
        return ToolReply::without_output(ToolStatus::Cancelled, "Cancelled before it was sent.");
    }
    // The running helper can keep an old permission result after revocation.
    // Ask a fresh process before sending any action.
    if let Err(reason) = computer_permissions::check(runtime_dir) {
        return ToolReply::failed(reason);
    }
    act(runtime_dir, device_id, action)
}

pub(super) fn act(runtime_dir: &Path, device_id: &str, action: &Value) -> ToolReply {
    let socket = match UnixStream::connect(runtime_dir.join("agent.sock")) {
        Ok(socket) => socket,
        Err(error) => {
            return ToolReply::failed(format!(
                "Computer use is unavailable because Agent's desktop service is not running on \
                 this Mac ({error}). Open Agent.app on this Mac; it starts the service."
            ));
        }
    };
    let response = exchange(socket, action).and_then(|response| {
        if response["ok"] == true {
            return Ok(response);
        }
        let error = response["error"].as_str();
        Err(io::Error::other(
            error.unwrap_or("The desktop action failed."),
        ))
    });
    let response = match response {
        Ok(response) => response,
        Err(error) if matches!(action["operation"].as_str(), Some("capture" | "windows")) => {
            return ToolReply::failed(error);
        }
        // The desktop service does not say whether it had already sent the input.
        Err(error) => {
            return ToolReply::interrupted(format!(
                "{error}. The action may have happened. Capture the desktop before trying again."
            ));
        }
    };
    match desktop_output(runtime_dir, device_id, &response["result"]) {
        Ok(output) => ToolReply::completed(output),
        Err(error) => ToolReply {
            error: Some(format!("The screenshot is unavailable: {error}")),
            ..ToolReply::completed(Value::Null)
        },
    }
}

fn exchange(mut socket: UnixStream, action: &Value) -> io::Result<Value> {
    socket.set_read_timeout(Some(Duration::from_secs(40)))?;
    socket.set_write_timeout(Some(Duration::from_secs(10)))?;
    socket.write_all(&serde_json::to_vec(action)?)?;
    socket.write_all(b"\n")?;
    let mut line = String::new();
    BufReader::new(socket.take(8 * 1024 * 1024)).read_line(&mut line)?;
    if line.is_empty() {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    serde_json::from_str(&line).map_err(io::Error::other)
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
