use super::tool_caller::{SendWithAccess, ToolCaller};
use super::tool_list::COMPUTER_OPERATIONS;
use super::tool_outcome::ToolOutcome;
use crate::devices::device_service::DeviceService;
use crate::devices::file_transfer::{CopyRequest, Endpoint};
use crate::devices::tool_call::{CallStore, ToolReply, call_id};
use crate::devices::tool_store::Tool;
use crate::devices::workspace_link::LinkRequest;
use crate::protocol::{Target, ToolName};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

/// Claude Code stops waiting for a reply after 60 seconds.
const LONGEST_WAIT_MS: u64 = 50_000;
/// The desktop service answers or gives up within this time.
const COMPUTER_WAIT: Duration = Duration::from_secs(45);

pub(crate) struct WorkspaceTools {
    workspace: String,
    pub(super) service: Arc<DeviceService>,
    pub(super) calls: Arc<CallStore>,
    /// Held while a call is saved and sent to its Mac.
    pub(super) starting: Mutex<()>,
    pub(super) transfers: PathBuf,
    pub(super) transfer_changes: RwLock<()>,
    /// Every device with Tool access, by the name this workspace gave it.
    device_list: Box<dyn Fn() -> Vec<Target> + Send + Sync>,
    send_with_grant: Box<SendWithAccess>,
}

impl WorkspaceTools {
    pub fn new(
        service: Arc<DeviceService>,
        workspace: &str,
        folder: &Path,
        device_list: impl Fn() -> Vec<Target> + Send + Sync + 'static,
        send_with_grant: impl Fn(&str, &mut dyn FnMut() -> io::Result<()>) -> io::Result<()>
        + Send
        + Sync
        + 'static,
    ) -> Arc<Self> {
        Arc::new(Self {
            workspace: workspace.into(),
            service,
            calls: CallStore::new(folder.join("tool_calls")),
            starting: Mutex::default(),
            transfers: folder.join("transfers"),
            transfer_changes: RwLock::default(),
            device_list: Box::new(device_list),
            send_with_grant: Box::new(send_with_grant),
        })
    }

    pub fn device_list(&self) -> Vec<Target> {
        (self.device_list)()
    }

    /// The service that runs chats, not a device whose tools they use.
    pub fn local_device(&self) -> Target {
        self.service.local_target()
    }

    pub fn state(&self, caller: &ToolCaller, workspace_name: &str) -> Value {
        let device_list: Vec<_> = self
            .allowed_devices(caller)
            .into_iter()
            .map(|device| {
                let info = self.info(&device.id);
                json!({
                    "id": device.id,
                    "name": device.name,
                    "online": info.is_ok(),
                    "tool_list": info.map_or(json!([]), |info| info["tool_list"].clone())
                })
            })
            .collect();
        json!({"workspace": workspace_name, "device_list": device_list})
    }

    /// Always answers in one shape, whatever went wrong.
    pub fn call(
        self: &Arc<Self>,
        caller: &ToolCaller,
        tool: ToolName,
        arguments: Value,
    ) -> ToolOutcome {
        let handle = arguments["handle"].clone();
        let mut outcome = self
            .run(caller, tool, arguments)
            .unwrap_or_else(|error| ToolReply::failed(error).into());
        outcome.handle = handle;
        outcome
    }

    fn run(
        self: &Arc<Self>,
        caller: &ToolCaller,
        tool: ToolName,
        arguments: Value,
    ) -> io::Result<ToolOutcome> {
        match tool {
            ToolName::Shell => {
                let call: ShellCall = parse(arguments)?;
                let id = self.id_for(caller, &call.handle)?;
                let wait = parse_wait(call.wait_ms)?;
                let device = self.device_id(caller, &call.device)?;
                let tool = Tool::Shell {
                    command: call.command,
                    cwd: call.cwd,
                    timeout_ms: call.timeout_ms,
                };
                self.start_on_mac(caller, &id, &device, tool, wait)
            }
            ToolName::Computer => {
                let call: ComputerCall = parse(arguments)?;
                let id = self.id_for(caller, &call.handle)?;
                let device = self.device_id(caller, &call.device)?;
                let operation = call.action["operation"].as_str().unwrap_or_default();
                if !COMPUTER_OPERATIONS.contains(&operation) {
                    return Err(io::Error::other("Unsupported computer action"));
                }
                let tool = Tool::Computer {
                    action: call.action,
                };
                self.start_on_mac(caller, &id, &device, tool, COMPUTER_WAIT)
            }
            ToolName::Copy => {
                let call: CopyCall = parse(arguments)?;
                let id = self.id_for(caller, &call.handle)?;
                let wait = parse_wait(call.wait_ms)?;
                let request = CopyRequest {
                    source: self.endpoint(caller, call.source)?,
                    destination: self.endpoint(caller, call.destination)?,
                    overwrite: call.overwrite,
                };
                self.start_copy(caller, &id, request, wait)
            }
            ToolName::Check => {
                let call: CheckCall = parse(arguments)?;
                let id = self.id_for(caller, &call.handle)?;
                let wait = parse_wait(call.wait_ms)?;
                let check = |wait_ms| LinkRequest::Check {
                    call: id.clone(),
                    wait_ms,
                };
                self.follow(caller, &id, wait, None, check)
            }
            ToolName::Cancel => {
                let call: CancelCall = parse(arguments)?;
                let id = self.id_for(caller, &call.handle)?;
                self.calls.cancel(&id);
                let cancel = |_| LinkRequest::Cancel { call: id.clone() };
                self.follow(caller, &id, Duration::from_secs(3), None, cancel)
            }
            _ => Err(io::Error::other("Unknown tool.")),
        }
    }

    fn id_for(&self, caller: &ToolCaller, handle: &str) -> io::Result<String> {
        let handle = uuid::Uuid::parse_str(handle)
            .map_err(|_| io::Error::other("Use a new UUID as the handle."))?;
        let owner = [self.workspace.as_str(), &caller.id];
        Ok(call_id(&owner, &handle.to_string()))
    }

    pub(super) fn send(
        &self,
        caller: &ToolCaller,
        device: &str,
        send: &mut dyn FnMut() -> io::Result<()>,
    ) -> io::Result<()> {
        (caller.send_with_access)(device, &mut || (self.send_with_grant)(device, send))
    }

    pub fn allowed_devices(&self, caller: &ToolCaller) -> Vec<Target> {
        let mut device_list = self.device_list();
        device_list.retain(|device| self.send(caller, &device.id, &mut || Ok(())).is_ok());
        device_list
    }

    fn device_id(&self, caller: &ToolCaller, device: &str) -> io::Result<String> {
        self.allowed_devices(caller)
            .into_iter()
            .find(|allowed| allowed.id == device || allowed.name == device)
            .map(|allowed| allowed.id)
            .ok_or_else(|| {
                io::Error::other(format!(
                    "There is no device \"{device}\" that you can use. Use the ID of an available device."
                ))
            })
    }

    fn endpoint(&self, caller: &ToolCaller, endpoint: Endpoint) -> io::Result<Endpoint> {
        if caller.uses_transfers && endpoint.device == "local" {
            return Ok(endpoint);
        }
        Ok(Endpoint {
            device: self.device_id(caller, &endpoint.device)?,
            path: endpoint.path,
        })
    }
}

fn parse<Arguments: DeserializeOwned>(arguments: Value) -> io::Result<Arguments> {
    serde_json::from_value(arguments).map_err(io::Error::other)
}

fn parse_wait(wait_ms: u64) -> io::Result<Duration> {
    if wait_ms > LONGEST_WAIT_MS {
        return Err(io::Error::other(format!(
            "Use a wait_ms from 0 to {LONGEST_WAIT_MS}. The work continues after that."
        )));
    }
    Ok(Duration::from_millis(wait_ms))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShellCall {
    handle: String,
    device: String,
    command: String,
    cwd: PathBuf,
    wait_ms: u64,
    timeout_ms: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ComputerCall {
    handle: String,
    device: String,
    action: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CopyCall {
    handle: String,
    source: Endpoint,
    destination: Endpoint,
    overwrite: bool,
    wait_ms: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckCall {
    handle: String,
    wait_ms: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CancelCall {
    handle: String,
}
