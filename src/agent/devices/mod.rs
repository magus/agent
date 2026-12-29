mod computer_permissions;
mod configured_service;
mod device_service;
mod device_store;
pub(crate) mod device_tools;
mod discovery;
#[cfg(not(target_os = "ios"))]
mod file_transfer;
mod identity;
#[cfg(not(target_os = "ios"))]
mod local_client;
#[cfg(any(not(target_os = "ios"), target_abi = "sim"))]
mod local_service_file;
mod system_name;
mod tailscale;
// An iPhone runs no tools.
#[cfg_attr(target_os = "ios", allow(dead_code))]
mod tool_call;
mod tool_connection;
mod tool_store;
mod transport;
#[cfg(not(target_os = "ios"))]
mod workspace_link;
#[cfg(not(target_os = "ios"))]
mod workspace_tools;

pub(crate) use configured_service::configured_service;
pub(crate) use device_service::{DeviceService, workspace_service_request};
#[cfg(not(target_os = "ios"))]
pub(crate) use local_client::{run_client_at, start_admin};
#[cfg(any(not(target_os = "ios"), target_abi = "sim"))]
pub(crate) use local_service_file::local_service_file;
#[cfg(not(target_os = "ios"))]
pub(crate) use tool_call::{ToolReply, ToolStatus, keep_deleting_old_results};
pub(crate) use tool_connection::ToolConnection;
#[cfg(not(target_os = "ios"))]
pub(crate) use workspace_link::keep_connected;
#[cfg(not(target_os = "ios"))]
pub(crate) use workspace_tools::{ToolCaller, ToolOutcome, WorkspaceTools, tool_list};

#[cfg(test)]
pub(crate) use device_service::{device_with_kind, replacement_service};
#[cfg(test)]
pub(crate) use workspace_link::LinkedMac;
#[cfg(test)]
pub(crate) use workspace_tools::TestWorkspace;
