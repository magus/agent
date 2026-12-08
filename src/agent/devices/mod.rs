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
mod tool_connection;
mod tool_store;
mod transport;
#[cfg(not(target_os = "ios"))]
mod wait_for_job;

pub(crate) use configured_service::configured_service;
pub(crate) use device_service::{DeviceService, workspace_service_request};
pub(crate) use device_store::DeviceStore;
#[cfg(not(target_os = "ios"))]
pub(crate) use file_transfer::CopyRequest;
#[cfg(not(target_os = "ios"))]
pub(crate) use local_client::{run_client_at, start_admin};
#[cfg(any(not(target_os = "ios"), target_abi = "sim"))]
pub(crate) use local_service_file::local_service_file;
pub(crate) use tool_connection::ToolConnection;
#[cfg(not(target_os = "ios"))]
pub(crate) use wait_for_job::wait_for_job;

#[cfg(test)]
pub(crate) use device_service::{device_with_kind, replacement_service};
