use crate::devices::DeviceStore;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

pub(crate) fn migrate_workspace(directory: &Path) -> io::Result<()> {
    let request: MigrationRequest = serde_json::from_reader(io::stdin().lock())?;
    let registry = prepare_registry(directory, request)?;
    let path = directory.join("workspaces.json");
    let staged = directory.join(format!(".migration-{}", uuid::Uuid::new_v4()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&staged)?;

    // Publish only a complete registry. An interrupted retry cannot replace another workspace.
    let publish = (|| {
        serde_json::to_writer_pretty(&mut file, &registry)?;
        file.flush()?;
        file.sync_all()?;
        match fs::hard_link(&staged, &path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                let existing: WorkspaceRegistry = serde_json::from_slice(&fs::read(&path)?)?;
                if existing != registry {
                    return Err(io::Error::other("Workspace registry already differs"));
                }
            }
            Err(error) => return Err(error),
        }
        fs::File::open(directory)?.sync_all()
    })();
    fs::remove_file(staged)?;
    publish
}

fn prepare_registry(directory: &Path, request: MigrationRequest) -> io::Result<WorkspaceRegistry> {
    let workspace_id = uuid::Uuid::parse_str(&request.workspace_id).map_err(io::Error::other)?;
    let verifier = &request.recovery_verifier;
    let valid_verifier = verifier.len() == 64 && verifier.bytes().all(|b| b.is_ascii_hexdigit());
    if !valid_verifier {
        return Err(io::Error::other("Expected a SHA-256 recovery verifier"));
    }

    super::ServiceStore::load(directory.to_owned())?;
    let device_store = DeviceStore::load(&directory.join("devices.json"))?;
    let mut access_by_device = BTreeMap::new();
    for peer in device_store.peer_list {
        if peer.may_control_us || peer.target {
            access_by_device.insert(
                peer.device.id(),
                DeviceAccess {
                    admin: peer.may_control_us,
                    tool: peer.target,
                },
            );
        }
    }
    let first_admin = access_by_device.get(&request.first_admin);
    if !first_admin.is_some_and(|grant| grant.admin) {
        return Err(io::Error::other(
            "First admin must match an approved client certificate",
        ));
    }

    let workspace_id = workspace_id.to_string();
    let workspace = Workspace {
        recovery_verifier: verifier.to_ascii_lowercase(),
        access_by_device,
        ..Default::default()
    };
    Ok(WorkspaceRegistry {
        migrated_workspace_id: Some(workspace_id.clone()),
        workspace_by_id: BTreeMap::from([(workspace_id, workspace)]),
        ..Default::default()
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MigrationRequest {
    workspace_id: String,
    first_admin: String,
    recovery_verifier: String,
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq)]
pub(super) struct WorkspaceRegistry {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub link_by_id: BTreeMap<String, super::workspace_service::PendingLink>,
    pub migrated_workspace_id: Option<String>,
    pub workspace_by_id: BTreeMap<String, Workspace>,
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq)]
pub(super) struct Workspace {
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
