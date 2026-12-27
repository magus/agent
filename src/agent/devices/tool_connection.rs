use super::device_service::{DeviceService, RemoteRequest};
#[cfg(not(target_os = "ios"))]
use super::tool_store::Tool;
use crate::protocol::Endpoint;
use crate::protocol::Target;
use serde_json::Value;
use std::io;
use std::sync::Arc;

pub(crate) struct ToolConnection {
    service: Arc<DeviceService>,
    workspace_tools: Option<WorkspaceTools>,
}

type AuthorizedDispatch =
    dyn Fn(&str, &mut dyn FnMut() -> io::Result<()>) -> io::Result<()> + Send + Sync;

type ToolDeviceName = dyn Fn(&str) -> Option<String> + Send + Sync;

struct WorkspaceTools {
    transfer_directory: std::path::PathBuf,
    /// Each workspace names its own devices. None means the device has no Tool access.
    device_name: Box<ToolDeviceName>,
    dispatch: Box<AuthorizedDispatch>,
}

impl ToolConnection {
    pub(crate) fn new(service: Arc<DeviceService>) -> Arc<Self> {
        Arc::new(Self {
            service,
            workspace_tools: None,
        })
    }

    #[cfg(not(target_os = "ios"))]
    pub(crate) fn for_workspace(
        service: Arc<DeviceService>,
        transfer_directory: std::path::PathBuf,
        device_name: impl Fn(&str) -> Option<String> + Send + Sync + 'static,
        dispatch: impl Fn(&str, &mut dyn FnMut() -> io::Result<()>) -> io::Result<()>
        + Send
        + Sync
        + 'static,
    ) -> Arc<Self> {
        let tools = WorkspaceTools {
            transfer_directory,
            device_name: Box::new(device_name),
            dispatch: Box::new(dispatch),
        };
        Arc::new(Self {
            service,
            workspace_tools: Some(tools),
        })
    }

    fn check_target(&self, host: &str) -> io::Result<()> {
        if let Some(tools) = &self.workspace_tools {
            (tools.dispatch)(host, &mut || Ok(()))?;
        }
        Ok(())
    }

    #[cfg(not(target_os = "ios"))]
    pub(crate) fn activate_workspace_tools(
        &self,
        controller: &Endpoint,
        workspace: &str,
    ) -> io::Result<()> {
        let device = self.service.workspace_device()?;
        self.service.configured_workspace_call(
            controller,
            serde_json::json!({
                "workspace_action":"activate_tool", "workspace_id":workspace, "device":device
            }),
        )?;
        self.service.trust_workspace_controller(controller.clone())
    }

    pub(crate) fn service_request(
        &self,
        configured: &Endpoint,
        host: &str,
        request: Value,
    ) -> io::Result<Value> {
        if configured.id() == host {
            return self.service.configured_workspace_call(configured, request);
        }

        self.service.call(host, RemoteRequest::Service { request })
    }

    pub(crate) fn local_device(&self) -> Target {
        self.service.local_target()
    }

    pub(crate) fn target_list(&self) -> Vec<Target> {
        let mut target_list = self.service.target_list();
        if let Some(tools) = &self.workspace_tools {
            target_list.retain_mut(|target| {
                let Some(name) = (tools.device_name)(&target.id) else {
                    return false;
                };
                target.name = name;
                true
            });
        }
        target_list
    }

    #[cfg(not(target_os = "ios"))]
    pub(crate) fn has_confined_local_files(&self) -> bool {
        !self.service.runs_tools()
    }

    #[cfg(not(target_os = "ios"))]
    pub(crate) fn copy_files(
        &self,
        request: &super::CopyRequest,
        check: impl Fn() -> io::Result<()>,
    ) -> io::Result<Value> {
        let directory = self
            .workspace_tools
            .as_ref()
            .map(|tools| tools.transfer_directory.as_path());
        let local = self.local_device();
        self.service.copy_files_in(request, directory, || {
            for endpoint in [&request.source, &request.destination] {
                if endpoint.device != "local" && endpoint.device != local.id {
                    self.check_target(&endpoint.device)?;
                }
            }
            check()
        })
    }

    #[cfg(not(target_os = "ios"))]
    pub(crate) fn read_capture(
        &self,
        host: &str,
        file: &Value,
        check: impl Fn() -> io::Result<()>,
    ) -> io::Result<Vec<u8>> {
        let endpoint: super::file_transfer::Endpoint = serde_json::from_value(file.clone())?;
        if endpoint.device != host {
            return Err(io::Error::other("Screenshot belongs to another device"));
        }
        self.service.read_capture(host, endpoint.path, || {
            self.check_target(host)?;
            check()
        })
    }

    pub(crate) fn info(&self, host: &str) -> io::Result<Value> {
        self.call(host, RemoteRequest::Info)
    }

    #[cfg(not(target_os = "ios"))]
    pub(crate) fn validate(&self, host: &str, tool: &Value) -> io::Result<()> {
        if !self.target_list().iter().any(|target| target.id == host) {
            return Err(io::Error::other(
                "Unknown or unauthorized target. Use a listed host ID.",
            ));
        }
        let tool: Tool = serde_json::from_value(tool.clone())?;
        tool.validate()
    }

    #[cfg(not(target_os = "ios"))]
    pub(crate) fn submit(&self, host: &str, id: &str, tool: Value) -> io::Result<Value> {
        let tool: Tool = serde_json::from_value(tool)?;
        self.call(
            host,
            RemoteRequest::Submit {
                id: id.into(),
                tool,
            },
        )
    }

    #[cfg(not(target_os = "ios"))]
    pub(crate) fn status(&self, host: &str, id: &str) -> io::Result<Value> {
        self.call(host, RemoteRequest::Status { id: id.into() })
    }

    #[cfg(not(target_os = "ios"))]
    pub(crate) fn status_for(&self, host: &str, id: &str, owner: &str) -> io::Result<Value> {
        self.check_target(host)?;
        let local = self.local_device();
        if host == local.id && !owner.is_empty() {
            // Preserve access to a saved local request without submitting it again.
            return serde_json::to_value(self.service.tool_store()?.get(owner, id)?)
                .map_err(io::Error::other);
        }
        if !owner.is_empty() && owner != local.id {
            return Err(io::Error::other(
                "This remote result belongs to the previous execution host. No action was repeated.",
            ));
        }
        self.status(host, id)
    }

    #[cfg(not(target_os = "ios"))]
    pub(crate) fn cancel(&self, host: &str, id: &str) -> io::Result<Value> {
        self.call(host, RemoteRequest::Cancel { id: id.into() })
    }

    fn call(&self, host: &str, request: RemoteRequest) -> io::Result<Value> {
        self.check_target(host)?;
        let local = self.service.local_target();
        if local.id != host {
            return self.service.call_when_authorized(host, request, |send| {
                match &self.workspace_tools {
                    Some(tools) => (tools.dispatch)(host, send),
                    None => send(),
                }
            });
        }
        let tools = self.service.tool_store()?;
        match request {
            RemoteRequest::Info => {
                let mut info = serde_json::to_value(self.service.device_tools())?;
                info["name"] = local.name.into();
                Ok(info)
            }
            RemoteRequest::Submit { id, tool } => {
                serde_json::to_value(tools.submit(host, &id, tool)?).map_err(io::Error::other)
            }
            RemoteRequest::Status { id } => {
                serde_json::to_value(tools.get(host, &id)?).map_err(io::Error::other)
            }
            RemoteRequest::Cancel { id } => {
                serde_json::to_value(tools.cancel(host, &id)?).map_err(io::Error::other)
            }
            _ => Err(io::Error::other("Unsupported tool request")),
        }
    }
}
