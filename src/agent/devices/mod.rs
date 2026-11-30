mod computer_permissions;
mod device_service;
mod device_store;
pub(crate) mod device_tools;
mod discovery;
#[cfg(not(target_os = "ios"))]
mod file_transfer;
mod identity;
#[cfg(not(target_os = "ios"))]
mod local_client;
mod system_name;
mod tailscale;
mod tool_connection;
mod tool_store;
mod transport;
#[cfg(not(target_os = "ios"))]
mod wait_for_job;

pub(crate) use device_service::DeviceService;
pub(crate) use device_store::{Device, DeviceStore};
#[cfg(not(target_os = "ios"))]
pub(crate) use file_transfer::CopyRequest;
#[cfg(not(target_os = "ios"))]
pub(crate) use local_client::{run_capture, run_client, run_client_at, run_copy, start_admin};
pub(crate) use tool_connection::ToolConnection;
#[cfg(not(target_os = "ios"))]
pub(crate) use wait_for_job::wait_for_job;

#[cfg(test)]
pub(crate) use device_service::{
    device_with_kind, loopback_workspace_service, replacement_service,
};
#[cfg(test)]
pub(crate) use device_store::Peer;

#[cfg(any(not(target_os = "ios"), target_abi = "sim"))]
pub(crate) fn local_service_file() -> Option<std::path::PathBuf> {
    std::env::var_os("AGENT_LOCAL_WORKSPACE_SERVICE").map(Into::into)
}
