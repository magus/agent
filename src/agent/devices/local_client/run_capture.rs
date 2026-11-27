use super::client::exchange;
use super::local_request::LocalRequest;
use crate::devices::device_service::RemoteRequest;
use crate::devices::file_transfer::{CopyRequest, Endpoint};
use crate::devices::tool_store::Tool;
use serde_json::json;
use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn run_capture(args: &[String]) -> io::Result<()> {
    let options = Options::parse(args)?;
    let runtime_dir = crate::platform::runtime_dir()?;
    let snapshot = exchange(&LocalRequest::List, &runtime_dir)?;
    let store = crate::devices::device_store::DeviceStore {
        peer_list: serde_json::from_value(snapshot["peer_list"].clone())?,
        ..Default::default()
    };
    let device_id = store.peer(&options.device)?.device.id();
    let call = |request| {
        exchange(
            &LocalRequest::Call {
                host: device_id.clone(),
                request,
            },
            &runtime_dir,
        )
    };
    let id = uuid::Uuid::new_v4().to_string();
    let mut action = json!({"operation": args[0]});
    if let Some(window_id) = options.window_id {
        action["window_id"] = window_id.into();
    }
    let submit = RemoteRequest::Submit {
        id: id.clone(),
        tool: Tool::Computer { action },
    };
    let job = call(submit).map_err(|error| io::Error::other(format!("Request {id}: {error}")))?;
    let job = crate::devices::wait_for_job(
        job,
        |_| Ok(()),
        || {
            call(RemoteRequest::Status { id: id.clone() })
                .map_err(|error| io::Error::other(format!("Retrieve request {id}: {error}")))
        },
    )?;
    let result = &job["result"];
    if job["status"] != "completed" || result["ok"] != true {
        return Err(io::Error::other(
            result["error"].as_str().unwrap_or("Capture failed"),
        ));
    }
    let desktop = &result["result"];
    let Some(output) = options.output else {
        println!("{}", serde_json::to_string_pretty(desktop)?);
        return Ok(());
    };
    let capture = &desktop["capture"];
    let source: Endpoint = serde_json::from_value(capture["file"].clone())?;
    if source.device != device_id {
        return Err(io::Error::other("Screenshot belongs to another device"));
    }
    let request = CopyRequest {
        source,
        destination: Endpoint {
            device: "local".into(),
            path: output,
        },
        overwrite: false,
    };
    let receipt = exchange(&LocalRequest::Copy(request), &runtime_dir).map_err(|error| {
        io::Error::other(format!("Capture {id} is saved on the device: {error}"))
    })?;
    let mut result = json!({"path":receipt["path"], "width":capture["width"], "height":capture["height"], "locked":desktop["locked"]});
    if let Some(window_id) = options.window_id {
        result["window_id"] = window_id.into();
    }
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}

struct Options {
    device: String,
    output: Option<PathBuf>,
    window_id: Option<u32>,
}

impl Options {
    fn parse(args: &[String]) -> io::Result<Self> {
        let capture = args[0] == "capture";
        let mut device = None;
        let mut output = None;
        let mut window_id = None;
        let mut fields = args[1..].iter();
        while let Some(name) = fields.next() {
            let value = fields
                .next()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| io::Error::other(format!("Missing value for {name}")))?;
            match name.as_str() {
                "--device" if device.is_none() => device = Some(value.clone()),
                "--output" if capture && output.is_none() => {
                    let path = std::path::absolute(Path::new(value))?;
                    if path
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .is_some_and(|ext| {
                            !["jpg", "jpeg"].contains(&ext.to_ascii_lowercase().as_str())
                        })
                    {
                        return Err(io::Error::other(
                            "Capture outputs JPEG. Use a .jpg or .jpeg path.",
                        ));
                    }
                    output = Some(path);
                }
                "--window-id" if capture && window_id.is_none() => {
                    window_id = Some(
                        value
                            .parse::<u32>()
                            .ok()
                            .filter(|id| *id > 0)
                            .ok_or_else(|| io::Error::other("Expected a positive window ID"))?,
                    );
                }
                _ => return Err(io::Error::other(format!("Unexpected option {name}"))),
            }
        }
        if capture && output.is_none() {
            return Err(io::Error::other("Specify --output PATH for the JPEG"));
        }
        Ok(Self {
            device: device.ok_or_else(|| io::Error::other("Specify --device NAME_OR_ID"))?,
            output,
            window_id,
        })
    }
}
