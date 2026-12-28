use super::workspace_clients::WorkspaceClient;
use crate::protocol::Target;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Every workspace the service hosts, as saved in their folders.
#[derive(Clone, Default)]
pub(super) struct WorkspaceRegistry {
    pub workspace_by_id: BTreeMap<String, Workspace>,
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq)]
pub(super) struct Workspace {
    pub name: String,
    pub secret_key_hash: String,
    /// Identifies this workspace to ChatGPT when an Admin signs in.
    pub chatgpt_host_id: String,
    pub device_by_id: BTreeMap<String, WorkspaceDevice>,
    #[serde(default)]
    pub device_request_by_id: BTreeMap<String, DeviceRequest>,
    #[serde(default)]
    pub invite_by_id: BTreeMap<String, DeviceAccess>,
    #[serde(default)]
    pub client_by_id: BTreeMap<String, WorkspaceClient>,
}

#[derive(Clone, Deserialize, Serialize, PartialEq)]
pub(super) struct WorkspaceDevice {
    pub name: String,
    #[serde(flatten)]
    pub access: DeviceAccess,
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq)]
pub(super) struct DeviceAccess {
    pub admin: bool,
    pub tool: bool,
}

/// A device that followed an invite and waits for an Admin.
#[derive(Clone, Deserialize, Serialize, PartialEq)]
pub(super) struct DeviceRequest {
    pub device: Target,
    #[serde(flatten)]
    pub access: DeviceAccess,
    pub approved: Option<bool>,
    pub expires_at: u64,
}

impl DeviceRequest {
    pub fn pending(&self, now: u64) -> bool {
        self.approved.is_none() && now < self.expires_at
    }
}
