use super::workspace_clients::WorkspaceClient;
use crate::protocol::{Endpoint, Target};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::net::SocketAddr;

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
    /// Saved when the device turns on its tools, so the service can reach it.
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<SavedEndpoint>,
}

#[derive(Clone, Deserialize, Serialize, PartialEq)]
pub(super) struct SavedEndpoint {
    address: SocketAddr,
    /// Base64 keeps the certificate on one line of the file.
    certificate: String,
}

impl SavedEndpoint {
    pub fn new(device: &Endpoint) -> Self {
        Self {
            address: device.address,
            certificate: STANDARD.encode(&device.certificate),
        }
    }

    pub fn load(&self, name: &str) -> io::Result<Endpoint> {
        Ok(Endpoint {
            name: name.into(),
            address: self.address,
            certificate: STANDARD
                .decode(&self.certificate)
                .map_err(io::Error::other)?,
        })
    }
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
