use crate::devices::DeviceStore;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

#[derive(Clone, Default, Deserialize, Serialize, PartialEq)]
pub(super) struct WorkspaceRegistry {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub link_by_id: BTreeMap<String, super::workspace_service::PendingLink>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub invite_by_id: BTreeMap<String, WorkspaceInvite>,
    pub migrated_workspace_id: Option<String>,
    pub workspace_by_id: BTreeMap<String, Workspace>,
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq)]
pub(super) struct WorkspaceInvite {
    pub workspace_id: String,
    pub access: DeviceAccess,
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq)]
pub(super) struct Workspace {
    #[serde(default)]
    pub name: String,
    pub recovery_verifier: String,
    pub access_by_device: BTreeMap<String, DeviceAccess>,
    #[serde(default)]
    pub name_by_device: BTreeMap<String, String>,
    #[serde(default)]
    pub access_history: Vec<AccessChange>,
}

#[derive(Clone, Deserialize, Serialize, PartialEq)]
pub(super) struct AccessChange {
    pub at: u64,
    pub action: String,
    pub actor: String,
    pub device: String,
    pub access: DeviceAccess,
}

impl Workspace {
    pub fn record_access(&mut self, action: &str, actor: &str, device: &str) {
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        self.access_history.push(AccessChange {
            at,
            action: action.into(),
            actor: actor.into(),
            device: device.into(),
            access: self
                .access_by_device
                .get(device)
                .cloned()
                .unwrap_or_default(),
        });
    }

    pub fn load_migrated_names(&mut self, directory: &Path) -> io::Result<()> {
        for peer in DeviceStore::load(&directory.join("devices.json"))?.peer_list {
            let id = peer.device.id();
            if self.access_by_device.contains_key(&id) {
                self.name_by_device
                    .entry(id)
                    .or_insert_with(|| peer.display_name().into());
            }
        }
        Ok(())
    }
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq)]
pub(super) struct DeviceAccess {
    pub admin: bool,
    pub tool: bool,
}
