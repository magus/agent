use super::central_service::CentralService;
use super::chatgpt::ChatGptClient;
use super::service_store::{ServiceStore, save_json};
use super::workspace_registry::{DeviceAccess, Workspace, WorkspaceInvite, WorkspaceRegistry};
use crate::devices::{DeviceService, ToolConnection};
use crate::protocol::Endpoint;
use crate::protocol::Target;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};

pub(super) struct WorkspaceService {
    registry: Arc<RwLock<WorkspaceRegistry>>,
    last_contact: Mutex<HashMap<(String, String), u64>>,
    service_by_id: Mutex<HashMap<String, Arc<CentralService>>>,
    devices: Arc<DeviceService>,
    directory: PathBuf,
}

impl WorkspaceService {
    pub fn load(directory: PathBuf, devices: Arc<DeviceService>) -> io::Result<Self> {
        let path = directory.join("workspaces.json");
        let mut registry = match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                if directory.join("conversations.json").exists() {
                    return Err(io::Error::other(
                        "Migrate the existing conversations before starting the workspace service.",
                    ));
                }
                WorkspaceRegistry::default()
            }
            Err(error) => return Err(error),
        };
        for (id, workspace) in &mut registry.workspace_by_id {
            if workspace.name.trim().is_empty() {
                workspace.name = super::default_workspace_name::default_workspace_name(id);
            }
        }
        if let Some(id) = &registry.migrated_workspace_id
            && let Some(workspace) = registry.workspace_by_id.get_mut(id)
        {
            workspace.load_migrated_names(&directory)?;
        }
        Ok(Self {
            registry: Arc::new(RwLock::new(registry)),
            last_contact: Mutex::default(),
            service_by_id: Mutex::default(),
            directory,
            devices,
        })
    }

    pub fn handle(&self, sender: Target, request: Value) -> io::Result<Value> {
        if let Some(workspace_id) = request["workspace_id"].as_str() {
            let registry = self.registry.read().unwrap();
            let member = registry
                .workspace_by_id
                .get(workspace_id)
                .is_some_and(|workspace| workspace.access_by_device.contains_key(&sender.id));
            if member {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                self.last_contact
                    .lock()
                    .unwrap()
                    .insert((workspace_id.into(), sender.id.clone()), now);
            }
        }
        let request: WorkspaceRequest = serde_json::from_value(request)?;
        match request {
            WorkspaceRequest::Memberships => {
                let registry = self.registry.read().unwrap();
                let ids: Vec<_> = registry
                    .workspace_by_id
                    .iter()
                    .filter(|(_, workspace)| workspace.is_admin(&sender.id))
                    .map(|(id, _)| id)
                    .collect();
                let migrated_id = registry
                    .migrated_workspace_id
                    .as_ref()
                    .filter(|id| ids.contains(id));
                let mut memberships = Vec::new();
                for (id, workspace) in &registry.workspace_by_id {
                    let Some(access) = workspace.access_by_device.get(&sender.id) else {
                        continue;
                    };
                    let device_name = workspace
                        .name_by_device
                        .get(&sender.id)
                        .unwrap_or(&sender.name);
                    memberships.push(json!({
                        "id": id,
                        "name": workspace.name,
                        "admin": access.admin,
                        "tool": access.tool,
                        "device_name": device_name
                    }));
                }

                let mut pending_requests = Vec::new();
                for (id, link) in &registry.link_by_id {
                    if link.requester.id != sender.id || link.decision.is_some() || !link.valid() {
                        continue;
                    }
                    let Some(workspace) = registry.workspace_by_id.get(&link.workspace_id) else {
                        continue;
                    };
                    pending_requests.push(json!({
                        "id": id,
                        "workspace_id": link.workspace_id,
                        "name": workspace.name,
                        "expires_at": link.expiry_timestamp()
                    }));
                }

                Ok(json!({
                    "pending_requests": pending_requests,
                    "workspace_list": ids,
                    "migrated_workspace_id": migrated_id,
                    "memberships": memberships
                }))
            }
            WorkspaceRequest::Create {
                workspace_id,
                recovery_verifier,
            } => {
                let id = canonical_id(&workspace_id)?;
                validate_verifier(&recovery_verifier)?;
                self.update(|registry| {
                    if let Some(existing) = registry.workspace_by_id.get(&id) {
                        if existing.is_admin(&sender.id)
                            && existing.recovery_verifier == recovery_verifier
                        {
                            return Ok(());
                        }
                        return Err(denied());
                    }
                    registry.check_distinct_key(&id, &recovery_verifier)?;
                    let first_admin = DeviceAccess {
                        admin: true,
                        tool: false,
                    };
                    let mut workspace = Workspace {
                        name: super::default_workspace_name::default_workspace_name(&id),
                        recovery_verifier,
                        name_by_device: BTreeMap::from([(sender.id.clone(), sender.name)]),
                        access_by_device: BTreeMap::from([(sender.id.clone(), first_admin)]),
                        ..Default::default()
                    };
                    workspace.record_access("create", &sender.id, &sender.id);
                    registry.workspace_by_id.insert(id.clone(), workspace);
                    Ok(())
                })?;
                Ok(json!({"workspace_id": id}))
            }
            WorkspaceRequest::LinkWithKey { secret_key, access } => {
                access.validate()?;
                let verifier = format!("{:x}", Sha256::digest(secret_key.as_bytes()));
                let mut workspace_id = String::new();
                self.update(|registry| {
                    let mut matches = registry
                        .workspace_by_id
                        .iter_mut()
                        .filter(|(_, workspace)| workspace.recovery_verifier == verifier);
                    let (id, workspace) = matches.next().ok_or_else(denied)?;
                    if matches.next().is_some() {
                        return Err(denied());
                    }
                    workspace_id = id.clone();
                    workspace.grant_access(&sender, &access);
                    workspace.record_access("key", &sender.id, &sender.id);
                    Ok(())
                })?;
                Ok(json!({"workspace_id":workspace_id}))
            }
            WorkspaceRequest::Rename { workspace_id, name } => {
                let name = name.trim();
                if name.is_empty() || name.chars().count() > 64 || name.contains(char::is_control) {
                    return Err(io::Error::other("Invalid workspace name"));
                }

                self.update(|registry| {
                    let workspace = registry.admin_workspace_mut(&workspace_id, &sender.id)?;
                    workspace.name = name.to_owned();
                    Ok(())
                })?;
                Ok(json!({"name":name}))
            }
            WorkspaceRequest::ReplaceSecretKey {
                workspace_id,
                recovery_verifier,
            } => {
                validate_verifier(&recovery_verifier)?;
                self.update(|registry| {
                    registry.check_distinct_key(&workspace_id, &recovery_verifier)?;
                    let workspace = registry.admin_workspace_mut(&workspace_id, &sender.id)?;
                    workspace.recovery_verifier = recovery_verifier;
                    Ok(())
                })?;
                Ok(json!({"replaced":true}))
            }
            WorkspaceRequest::CreateInvite {
                workspace_id,
                access,
            } => self.update(|registry| {
                registry.admin_workspace_mut(&workspace_id, &sender.id)?;
                if let Some((id, _)) = registry.invite_by_id.iter().find(|(_, invite)| {
                    invite.workspace_id == workspace_id && invite.access == access
                }) {
                    return Ok(json!({"invite_id": id}));
                }

                let id = uuid::Uuid::new_v4().to_string();
                registry.invite_by_id.insert(
                    id.clone(),
                    WorkspaceInvite {
                        workspace_id,
                        access,
                    },
                );
                Ok(json!({"invite_id": id}))
            }),
            WorkspaceRequest::PreviewInvite { invite_id } => {
                let registry = self.registry.read().unwrap();
                let preview = registry.invite_by_id.get(&invite_id).and_then(|invite| {
                    let workspace = registry.workspace_by_id.get(&invite.workspace_id)?;
                    Some(workspace.join_preview(&invite.access))
                });
                Ok(json!({"workspace": preview}))
            }
            WorkspaceRequest::PreviewRecovery { recovery_verifier } => {
                validate_verifier(&recovery_verifier)?;
                let registry = self.registry.read().unwrap();
                let preview = registry
                    .workspace_by_id
                    .values()
                    .find(|workspace| workspace.recovery_verifier == recovery_verifier)
                    .map(|workspace| {
                        workspace.join_preview(&DeviceAccess {
                            admin: true,
                            tool: false,
                        })
                    });
                Ok(json!({"workspace": preview}))
            }
            WorkspaceRequest::BeginLink { invite_id } => self.update(|registry| {
                let invite = registry.invite_by_id.get(&invite_id).ok_or_else(denied)?;
                let workspace_id = invite.workspace_id.clone();
                let access = invite.access.clone();

                let links = &mut registry.link_by_id;
                links.retain(|_, link| link.valid());
                let already_linked = registry
                    .workspace_by_id
                    .get(&workspace_id)
                    .and_then(|workspace| workspace.access_by_device.get(&sender.id))
                    .is_some_and(|grant| {
                        (!access.admin || grant.admin) && (!access.tool || grant.tool)
                    });
                if already_linked {
                    return Ok(json!({"status":"approved","workspace_id":workspace_id}));
                }
                if let Some((id, link)) = links.iter().find(|(_, link)| {
                    link.workspace_id == workspace_id
                        && link.requester.id == sender.id
                        && link.access == access
                        && link.decision.is_none()
                }) {
                    return Ok(json!({"request_id":id,"expires_at":link.expiry_timestamp()}));
                }
                links.retain(|_, link| {
                    link.workspace_id != workspace_id || link.requester.id != sender.id
                });
                if links
                    .values()
                    .filter(|link| link.decision.is_none())
                    .count()
                    >= 512
                {
                    return Err(io::Error::other(
                        "Too many pending requests. Try again later.",
                    ));
                }
                let id = uuid::Uuid::new_v4().to_string();
                let link = PendingLink {
                    workspace_id,
                    requester: sender,
                    access,
                    decision: None,
                    created: std::time::SystemTime::now(),
                };
                let expires_at = link.expiry_timestamp();
                links.insert(id.clone(), link);
                Ok(json!({"request_id":id,"expires_at":expires_at}))
            }),
            WorkspaceRequest::CancelLink {
                workspace_id,
                request_id,
            } => {
                self.update(|registry| {
                    let links = &mut registry.link_by_id;
                    if let Some(link) = links.get(&request_id) {
                        if link.workspace_id != workspace_id || link.requester.id != sender.id {
                            return Err(denied());
                        }
                        if link.decision == Some(true) {
                            return Err(io::Error::other("Access was already approved."));
                        }
                        links.remove(&request_id);
                    }
                    Ok(())
                })?;
                Ok(json!({}))
            }
            WorkspaceRequest::PendingLinks { workspace_id } => {
                let registry = self.registry.read().unwrap();
                if !registry
                    .workspace_by_id
                    .get(&workspace_id)
                    .is_some_and(|w| w.is_admin(&sender.id))
                {
                    return Err(denied());
                }
                let mut requests = BTreeMap::new();
                for (id, link) in &registry.link_by_id {
                    if link.workspace_id == workspace_id && link.valid() && link.decision.is_none()
                    {
                        requests.insert(id, json!({"device":link.requester, "access":link.access, "expires_at":link.expiry_timestamp()}));
                    }
                }
                Ok(json!({"request_by_id":requests}))
            }
            WorkspaceRequest::DecideLink {
                workspace_id,
                request_id,
                approve,
            } => {
                self.update(|registry| {
                    let link = registry
                        .link_by_id
                        .get(&request_id)
                        .cloned()
                        .filter(|link| {
                            link.workspace_id == workspace_id
                                && link.valid()
                                && link.decision.is_none()
                        })
                        .ok_or_else(|| io::Error::other("This request is no longer pending."))?;
                    let workspace = registry.admin_workspace_mut(&workspace_id, &sender.id)?;
                    if approve {
                        workspace.grant_access(&link.requester, &link.access);
                    }
                    workspace.record_access(
                        if approve { "approve" } else { "deny" },
                        &sender.id,
                        &link.requester.id,
                    );
                    registry.link_by_id.get_mut(&request_id).unwrap().decision = Some(approve);
                    Ok(())
                })?;
                Ok(json!({}))
            }
            WorkspaceRequest::RequestStatus {
                workspace_id,
                request_id,
            } => {
                let registry = self.registry.read().unwrap();
                let state = match registry.link_by_id.get(&request_id) {
                    Some(link)
                        if link.workspace_id == workspace_id
                            && link.requester.id == sender.id
                            && link.valid() =>
                    {
                        match link.decision {
                            Some(true) => "approved",
                            Some(false) => "denied",
                            None => {
                                return Ok(
                                    json!({"status":"pending", "expires_at":link.expiry_timestamp()}),
                                );
                            }
                        }
                    }
                    _ => "expired",
                };
                Ok(json!({"status":state}))
            }
            WorkspaceRequest::RemoveAccess {
                workspace_id,
                device_id,
                access,
                recovery_key,
            } => {
                self.update(|registry| {
                    let workspace = registry.admin_workspace_mut(&workspace_id, &sender.id)?;
                    let last_admin = access.admin
                        && workspace.is_admin(&device_id)
                        && workspace
                            .access_by_device
                            .values()
                            .filter(|grant| grant.admin)
                            .count()
                            == 1;
                    if last_admin {
                        let key = recovery_key.as_ref().ok_or_else(|| {
                            io::Error::other(
                                "Verify your secret key before removing the last admin",
                            )
                        })?;
                        if format!("{:x}", Sha256::digest(key.as_bytes()))
                            != workspace.recovery_verifier
                        {
                            return Err(denied());
                        }
                    }
                    if let Some(grant) = workspace.access_by_device.get_mut(&device_id) {
                        grant.admin &= !access.admin;
                        grant.tool &= !access.tool;
                        if !grant.admin && !grant.tool {
                            workspace.access_by_device.remove(&device_id);
                            workspace.name_by_device.remove(&device_id);
                        }
                    }
                    workspace.record_access("remove", &sender.id, &device_id);
                    registry.link_by_id.retain(|_, link| {
                        link.workspace_id != workspace_id || link.requester.id != device_id
                    });
                    Ok(())
                })?;
                Ok(json!({"removed":true}))
            }
            WorkspaceRequest::ActivateTool {
                workspace_id,
                device,
            } => {
                let registry = self.registry.read().unwrap();
                let granted = registry
                    .workspace_by_id
                    .get(&workspace_id)
                    .and_then(|workspace| workspace.access_by_device.get(&sender.id))
                    .is_some_and(|access| access.tool);
                if !granted || device.id() != sender.id {
                    return Err(denied());
                }
                self.devices.register_workspace_target(device)?;
                Ok(json!({"activated":true}))
            }
            WorkspaceRequest::LinkStatus { workspace_id } => {
                let registry = self.registry.read().unwrap();
                let access = registry
                    .workspace_by_id
                    .get(&workspace_id)
                    .and_then(|workspace| workspace.access_by_device.get(&sender.id));
                Ok(json!({"access":access}))
            }
            WorkspaceRequest::Access { workspace_id } => {
                let registry = self.registry.read().unwrap();
                let workspace = registry
                    .workspace_by_id
                    .get(&workspace_id)
                    .filter(|workspace| workspace.is_admin(&sender.id))
                    .ok_or_else(denied)?;
                let contact = self.last_contact.lock().unwrap();
                let last_contact_by_device: BTreeMap<_, _> = workspace
                    .access_by_device
                    .keys()
                    .filter_map(|id| {
                        let at = contact.get(&(workspace_id.clone(), id.clone()))?;
                        Some((id, at))
                    })
                    .collect();
                Ok(json!({
                    "access_by_device":workspace.access_by_device,
                    "name_by_device":workspace.name_by_device,
                    "last_contact_by_device":last_contact_by_device
                }))
            }
            WorkspaceRequest::Request {
                workspace_id,
                request,
            } => {
                let service = self.for_admin(&workspace_id, &sender.id)?;
                service.handle(sender, request)
            }
        }
    }

    fn for_admin(&self, id: &str, device: &str) -> io::Result<Arc<CentralService>> {
        let id = canonical_id(id)?;
        let registry = self.registry.read().unwrap();
        if !registry
            .workspace_by_id
            .get(&id)
            .is_some_and(|workspace| workspace.is_admin(device))
        {
            return Err(denied());
        }
        let mut services = self.service_by_id.lock().unwrap();
        if let Some(service) = services.get(&id) {
            return Ok(service.clone());
        }
        let migrated = registry.migrated_workspace_id.as_ref() == Some(&id);
        let directory = if migrated {
            self.directory.clone()
        } else {
            self.directory.join("workspaces").join(&id)
        };
        let store = ServiceStore::load(directory.clone())?;
        let client = if migrated {
            ChatGptClient::new_central(&directory)?
        } else {
            ChatGptClient::new_workspace(&directory, &id)?
        };
        let devices = self.tools_for(&id, directory.join("transfers"));
        let service = Arc::new(CentralService::new(
            Arc::new(store),
            Arc::new(client),
            devices,
        ));
        services.insert(id, service.clone());
        Ok(service)
    }

    fn tools_for(&self, id: &str, directory: PathBuf) -> Arc<ToolConnection> {
        let grants = self.registry.clone();
        let workspace_id = id.to_owned();
        let dispatch = move |target: &str, send: &mut dyn FnMut() -> io::Result<()>| {
            let registry = grants.read().unwrap();
            let allowed = registry
                .workspace_by_id
                .get(&workspace_id)
                .and_then(|workspace| workspace.access_by_device.get(target))
                .is_some_and(|access| access.tool);
            if !allowed {
                return Err(denied());
            }
            // Revocation waits only for an admitted dispatch to finish writing its request.
            send()
        };
        ToolConnection::for_workspace(self.devices.clone(), directory, dispatch)
    }

    fn update<T>(
        &self,
        change: impl FnOnce(&mut WorkspaceRegistry) -> io::Result<T>,
    ) -> io::Result<T> {
        let mut current = self.registry.write().unwrap();
        let mut next = current.clone();
        let result = change(&mut next)?;
        if next == *current {
            return Ok(result);
        }
        save_json(&self.directory.join("workspaces.json"), &next)?;
        *current = next;
        Ok(result)
    }
}

#[derive(Clone, PartialEq, Deserialize, serde::Serialize)]
pub(super) struct PendingLink {
    workspace_id: String,
    requester: Target,
    access: DeviceAccess,
    decision: Option<bool>,
    created: std::time::SystemTime,
}

impl PendingLink {
    fn expires_at(&self) -> std::time::SystemTime {
        self.created + std::time::Duration::from_secs(600)
    }

    fn expiry_timestamp(&self) -> f64 {
        self.expires_at()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64()
    }

    fn valid(&self) -> bool {
        self.decision.is_some() || std::time::SystemTime::now() < self.expires_at()
    }
}

impl DeviceAccess {
    fn validate(&self) -> io::Result<()> {
        if self.admin || self.tool {
            Ok(())
        } else {
            Err(io::Error::other("Choose access for this device."))
        }
    }
}

impl WorkspaceRegistry {
    fn check_distinct_key(&self, id: &str, verifier: &str) -> io::Result<()> {
        if self
            .workspace_by_id
            .iter()
            .any(|(other, workspace)| other != id && workspace.recovery_verifier == verifier)
        {
            return Err(denied());
        }
        Ok(())
    }

    fn admin_workspace_mut(&mut self, id: &str, device: &str) -> io::Result<&mut Workspace> {
        self.workspace_by_id
            .get_mut(id)
            .filter(|workspace| workspace.is_admin(device))
            .ok_or_else(denied)
    }
}

impl Workspace {
    fn join_preview(&self, access: &DeviceAccess) -> Value {
        json!({"name": self.name, "admin": access.admin, "tool": access.tool})
    }

    fn grant_access(&mut self, device: &Target, access: &DeviceAccess) {
        let grant = self.access_by_device.entry(device.id.clone()).or_default();
        grant.admin |= access.admin;
        grant.tool |= access.tool;
        self.name_by_device
            .insert(device.id.clone(), device.name.clone());
    }

    fn is_admin(&self, device: &str) -> bool {
        self.access_by_device
            .get(device)
            .is_some_and(|grant| grant.admin)
    }
}

fn canonical_id(id: &str) -> io::Result<String> {
    uuid::Uuid::parse_str(id)
        .map(|id| id.to_string())
        .map_err(io::Error::other)
}

fn validate_verifier(verifier: &str) -> io::Result<()> {
    if verifier.len() == 64
        && verifier
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        Ok(())
    } else {
        Err(io::Error::other("Invalid recovery verifier"))
    }
}

fn denied() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, "Workspace access denied")
}

#[derive(Deserialize)]
#[serde(
    tag = "workspace_action",
    rename_all = "snake_case",
    deny_unknown_fields
)]
enum WorkspaceRequest {
    Memberships,
    ActivateTool {
        workspace_id: String,
        device: Endpoint,
    },
    LinkStatus {
        workspace_id: String,
    },
    CreateInvite {
        workspace_id: String,
        access: DeviceAccess,
    },
    PreviewInvite {
        invite_id: String,
    },
    PreviewRecovery {
        recovery_verifier: String,
    },
    BeginLink {
        invite_id: String,
    },
    CancelLink {
        workspace_id: String,
        request_id: String,
    },
    PendingLinks {
        workspace_id: String,
    },
    DecideLink {
        workspace_id: String,
        request_id: String,
        approve: bool,
    },
    RequestStatus {
        workspace_id: String,
        request_id: String,
    },
    RemoveAccess {
        workspace_id: String,
        device_id: String,
        access: DeviceAccess,
        recovery_key: Option<String>,
    },
    Create {
        workspace_id: String,
        recovery_verifier: String,
    },
    LinkWithKey {
        secret_key: String,
        access: DeviceAccess,
    },
    Rename {
        workspace_id: String,
        name: String,
    },
    ReplaceSecretKey {
        workspace_id: String,
        recovery_verifier: String,
    },
    Access {
        workspace_id: String,
    },
    Request {
        workspace_id: String,
        request: Value,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unnamed_workspaces_keep_their_generated_names_after_restart() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&directory).unwrap();
        let devices = crate::devices::device_with_kind("name test", false);
        let load = || WorkspaceService::load(directory.clone(), devices.clone()).unwrap();
        let workspace = uuid::Uuid::new_v4().to_string();
        let admin = Target {
            id: "owner".into(),
            name: "Test Mac".into(),
        };
        let create = json!({"workspace_action":"create","workspace_id":workspace,"recovery_verifier":"a".repeat(64)});
        load().handle(admin, create).unwrap();

        let path = directory.join("workspaces.json");
        let mut stored: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        let record = stored["workspace_by_id"][&workspace]
            .as_object_mut()
            .unwrap();
        let name = record.remove("name").unwrap();
        assert_eq!(name.as_str().unwrap().split_whitespace().count(), 2);
        fs::write(&path, serde_json::to_vec(&stored).unwrap()).unwrap();

        let loaded_name = || {
            let service = load();
            let registry = service.registry.read().unwrap();
            registry.workspace_by_id[&workspace].name.clone()
        };
        assert_eq!(loaded_name(), name.as_str().unwrap());

        stored["workspace_by_id"][&workspace]["name"] = json!("Studio");
        fs::write(&path, serde_json::to_vec(&stored).unwrap()).unwrap();
        assert_eq!(loaded_name(), "Studio");

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn workspace_membership_protects_saved_conversations_after_restart() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&directory).unwrap();
        let devices = crate::devices::device_with_kind("workspace-test", false);
        let service = WorkspaceService::load(directory.clone(), devices.clone()).unwrap();
        let alice = Target {
            id: "first-device".into(),
            name: "Mac".into(),
        };
        let bob = Target {
            id: "second-device".into(),
            name: "Mac".into(),
        };
        let phone = Target {
            id: "third-device".into(),
            name: "Phone".into(),
        };
        let first_id = uuid::Uuid::new_v4().to_string();
        let second_id = uuid::Uuid::new_v4().to_string();
        let recovery = uuid::Uuid::new_v4().to_string();
        let verifier = format!("{:x}", Sha256::digest(recovery.as_bytes()));

        for (owner, id) in [(&alice, &first_id), (&bob, &second_id)] {
            let create = json!({"workspace_action":"create","workspace_id":id,
                "recovery_verifier": if id == &first_id { verifier.clone() } else {format!("{:x}", Sha256::digest(uuid::Uuid::new_v4().as_bytes()))}});
            service.handle(owner.clone(), create.clone()).unwrap();
            service.handle(owner.clone(), create).unwrap();
        }

        let conversation = uuid::Uuid::new_v4().to_string();
        let route = |workspace: &str, request: Value| {
            json!({
                "workspace_action":"request", "workspace_id":workspace, "request":request
            })
        };
        service
            .handle(
                alice.clone(),
                route(
                    &first_id,
                    json!({
                        "action":"create","id":conversation,"title":"Saved conversation"
                    }),
                ),
            )
            .unwrap();
        drop(service);

        let service = WorkspaceService::load(directory.clone(), devices).unwrap();
        let list = json!({"action":"list"});
        assert!(
            service
                .handle(bob.clone(), route(&first_id, list.clone()))
                .is_err()
        );
        assert!(service.handle(bob.clone(), list.clone()).is_err());
        let own = service
            .handle(bob.clone(), route(&second_id, list.clone()))
            .unwrap();
        assert_eq!(own["conversation_list"], json!([]));
        let read = json!({"action":"get","id":conversation});
        assert!(
            service
                .handle(bob.clone(), route(&second_id, read))
                .is_err()
        );

        let recover = json!({"workspace_action":"link_with_key","secret_key":recovery,"access":{"admin":true,"tool":false}});
        service.handle(phone.clone(), recover.clone()).unwrap();
        let listing = service
            .handle(phone.clone(), route(&first_id, list))
            .unwrap();
        assert_eq!(listing["conversation_list"][0]["id"], conversation);
        let new_verifier = format!("{:x}", Sha256::digest(uuid::Uuid::new_v4().as_bytes()));
        service
            .handle(
                phone,
                json!({"workspace_action":"replace_secret_key","workspace_id":first_id,
            "recovery_verifier":new_verifier}),
            )
            .unwrap();
        assert!(service.handle(bob, recover).is_err());
        fs::remove_dir_all(directory).unwrap();
    }
}

#[cfg(test)]
mod link_tests {
    use super::*;

    fn begin_invite(
        service: &WorkspaceService,
        admin: &Target,
        workspace: &str,
        access: Value,
    ) -> Value {
        let create =
            json!({"workspace_action":"create_invite","workspace_id":workspace,"access":access});
        let invite = service.handle(admin.clone(), create).unwrap();
        json!({"workspace_action":"begin_link","invite_id":invite["invite_id"]})
    }

    #[test]
    fn settings_preserve_pending_requests_and_require_admin_access() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&directory).unwrap();
        let devices = crate::devices::device_with_kind("settings service", false);
        let load = || WorkspaceService::load(directory.clone(), devices.clone()).unwrap();
        let service = load();
        let admin = Target {
            id: "owner".into(),
            name: "Mac".into(),
        };
        let guest = Target {
            id: "guest".into(),
            name: "Phone".into(),
        };
        let id = uuid::Uuid::new_v4().to_string();
        let create = json!({"workspace_action":"create","workspace_id":id,"recovery_verifier":"a".repeat(64)});
        service.handle(admin.clone(), create).unwrap();

        let access = json!({"admin":false,"tool":false});
        let begin = begin_invite(&service, &admin, &id, access);
        let pending = service.handle(guest.clone(), begin.clone()).unwrap();
        let rename =
            |name: &str| json!({"workspace_action":"rename","workspace_id":id,"name":name});
        let replace = json!({"workspace_action":"replace_secret_key","workspace_id":id,"recovery_verifier":"b".repeat(64)});
        assert!(service.handle(guest.clone(), rename("Other")).is_err());
        assert!(service.handle(guest.clone(), replace.clone()).is_err());
        let longest = "界".repeat(64);
        service.handle(admin.clone(), rename(&longest)).unwrap();
        for invalid in ["  ", "Two\nlines", &"界".repeat(65)] {
            assert!(service.handle(admin.clone(), rename(invalid)).is_err());
        }

        service
            .handle(admin.clone(), rename("  Quiet Lake  "))
            .unwrap();
        service.handle(admin.clone(), replace).unwrap();

        let service = load();
        let memberships = json!({"workspace_action":"memberships"});
        let owner = service.handle(admin.clone(), memberships.clone()).unwrap();
        assert_eq!(owner["memberships"][0]["name"], "Quiet Lake");
        let waiting = service.handle(guest.clone(), memberships).unwrap();
        let request = &waiting["pending_requests"][0];
        assert_eq!(request["id"], pending["request_id"]);
        assert_eq!(request["expires_at"], pending["expires_at"]);
        assert_eq!(request["name"], "Quiet Lake");
        let preview = json!({"workspace_action":"preview_invite","invite_id":begin["invite_id"]});
        assert_eq!(
            service.handle(guest, preview).unwrap()["workspace"]["name"],
            "Quiet Lake"
        );
        let approve = json!({"workspace_action":"decide_link","workspace_id":id,"request_id":pending["request_id"],"approve":true});
        service.handle(admin, approve).unwrap();
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn preview_does_not_enroll_and_an_invite_can_grant_neither_role() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&directory).unwrap();
        let devices = crate::devices::device_with_kind("preview service", false);
        let service = WorkspaceService::load(directory.clone(), devices).unwrap();
        let admin = Target {
            id: "owner".into(),
            name: "Studio Mac".into(),
        };
        let guest = Target {
            id: "guest".into(),
            name: "Guest".into(),
        };
        let workspace = uuid::Uuid::new_v4().to_string();
        let verifier = format!("{:x}", Sha256::digest(b"test recovery key"));
        service.handle(admin.clone(), json!({
            "workspace_action":"create","workspace_id":workspace,"recovery_verifier":verifier
        })).unwrap();

        let access = json!({"admin":false,"tool":false});
        let mint =
            json!({"workspace_action":"create_invite","workspace_id":workspace,"access":access});
        assert!(service.handle(guest.clone(), mint).is_err());
        let begin = begin_invite(&service, &admin, &workspace, access.clone());

        let registry_file = directory.join("workspaces.json");
        let original = fs::read(&registry_file).unwrap();
        let preview = json!({"workspace_action":"preview_recovery","recovery_verifier":verifier});
        let reply = service.handle(guest.clone(), preview).unwrap();
        assert_eq!(reply["workspace"]["admin"], true);
        assert_eq!(reply["workspace"]["tool"], false);
        let unknown = json!({"workspace_action":"preview_invite","invite_id":workspace});
        assert!(service.handle(guest.clone(), unknown).unwrap()["workspace"].is_null());
        assert_eq!(fs::read(&registry_file).unwrap(), original);

        let pending = service.handle(guest.clone(), begin.clone()).unwrap();
        let memberships = json!({"workspace_action":"memberships"});
        let waiting = service.handle(guest.clone(), memberships.clone()).unwrap();
        assert_eq!(waiting["memberships"], json!([]));
        assert_eq!(
            waiting["pending_requests"],
            json!([{
                "id":pending["request_id"], "workspace_id":workspace,
                "name":super::super::default_workspace_name::default_workspace_name(&workspace),
                "expires_at":pending["expires_at"]
            }])
        );
        let owner = service.handle(admin.clone(), memberships.clone()).unwrap();
        assert_eq!(owner["pending_requests"], json!([]));

        let cancel = json!({"workspace_action":"cancel_link","workspace_id":workspace,
            "request_id":pending["request_id"]});
        assert!(service.handle(admin.clone(), cancel.clone()).is_err());
        service.handle(guest.clone(), cancel).unwrap();
        let cancelled = service.handle(guest.clone(), memberships.clone()).unwrap();
        assert_eq!(cancelled["pending_requests"], json!([]));

        let pending = service.handle(guest.clone(), begin.clone()).unwrap();
        let deny = json!({"workspace_action":"decide_link","workspace_id":workspace,
            "request_id":pending["request_id"],"approve":false});
        service.handle(admin.clone(), deny).unwrap();
        let denied = service.handle(guest.clone(), memberships.clone()).unwrap();
        assert_eq!(denied["pending_requests"], json!([]));

        let pending = service.handle(guest.clone(), begin.clone()).unwrap();
        {
            let mut registry = service.registry.write().unwrap();
            let id = pending["request_id"].as_str().unwrap();
            registry.link_by_id.get_mut(id).unwrap().created = std::time::UNIX_EPOCH;
        }
        let expired = service.handle(guest.clone(), memberships.clone()).unwrap();
        assert_eq!(expired["pending_requests"], json!([]));

        let pending = service.handle(guest.clone(), begin.clone()).unwrap();
        let decision = json!({"workspace_action":"decide_link","workspace_id":workspace,
            "request_id":pending["request_id"],"approve":true});
        service.handle(admin, decision).unwrap();
        let joined = service.handle(guest.clone(), memberships).unwrap();
        assert_eq!(joined["pending_requests"], json!([]));
        assert_eq!(joined["workspace_list"], json!([]));
        assert_eq!(
            joined["memberships"],
            json!([{
                "id":workspace, "name":super::super::default_workspace_name::default_workspace_name(&workspace),
                "admin":false, "tool":false, "device_name":"Guest"
            }])
        );
        assert_eq!(service.handle(guest, begin).unwrap()["status"], "approved");
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn two_admins_settle_one_request_and_the_secret_grants_only_requested_access() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&directory).unwrap();
        let devices = crate::devices::device_with_kind("workspace-test", false);
        let service = WorkspaceService::load(directory.clone(), devices).unwrap();
        let device = |name: &str| Target {
            id: name.into(),
            name: name.into(),
        };
        let alice = device("Alice");
        let bob = device("Bob");
        let guest = device("Guest");
        let workspace = uuid::Uuid::new_v4().to_string();
        let key = uuid::Uuid::new_v4().to_string();
        let verifier = format!("{:x}", Sha256::digest(key.as_bytes()));
        service.handle(alice.clone(), json!({"workspace_action":"create","workspace_id":workspace,"recovery_verifier":verifier})).unwrap();
        let key_link = |key: &str, admin, tool| json!({"workspace_action":"link_with_key","secret_key":key,"access":{"admin":admin,"tool":tool}});
        service
            .handle(bob.clone(), key_link(&key, true, false))
            .unwrap();
        let access = json!({"admin":false,"tool":true});
        let begin = begin_invite(&service, &alice, &workspace, access.clone());
        let admin_request = begin_invite(
            &service,
            &alice,
            &workspace,
            json!({"admin":true,"tool":false}),
        );
        let preview_request =
            json!({"workspace_action":"preview_invite","invite_id":begin["invite_id"]});
        let preview = service.handle(guest.clone(), preview_request).unwrap();
        assert_eq!(preview["workspace"]["tool"], true);
        assert_eq!(preview["workspace"]["admin"], false);

        let mut modified = begin.clone();
        modified["access"] = json!({"admin":true,"tool":true});
        assert!(service.handle(guest.clone(), modified).is_err());

        assert_eq!(
            service.handle(bob.clone(), admin_request).unwrap(),
            json!({"status":"approved","workspace_id":workspace})
        );
        let inbox = json!({"workspace_action":"pending_links","workspace_id":workspace});
        assert_eq!(
            service.handle(alice.clone(), inbox).unwrap()["request_by_id"],
            json!({})
        );
        let pending = service.handle(guest.clone(), begin.clone()).unwrap();
        let devices = service.devices.clone();
        drop(service);
        let service = WorkspaceService::load(directory.clone(), devices.clone()).unwrap();
        assert_eq!(
            service.handle(guest.clone(), begin.clone()).unwrap(),
            pending
        );
        let id = pending["request_id"].as_str().unwrap();
        let deadline = &pending["expires_at"];
        assert!(deadline.is_number());
        let status =
            json!({"workspace_action":"request_status","workspace_id":workspace,"request_id":id});
        assert_eq!(
            &service.handle(guest.clone(), status).unwrap()["expires_at"],
            deadline
        );
        let inbox = json!({"workspace_action":"pending_links","workspace_id":workspace});
        assert!(service.handle(guest.clone(), inbox.clone()).is_err());
        for admin in [&alice, &bob] {
            let list = service.handle(admin.clone(), inbox.clone()).unwrap();
            assert_eq!(list["request_by_id"][id]["access"], access);
            assert_eq!(&list["request_by_id"][id]["expires_at"], deadline);
        }

        let decide = |approve| json!({"workspace_action":"decide_link","workspace_id":workspace,"request_id":id,"approve":approve});
        let barrier = std::sync::Barrier::new(2);
        let decide_at_once = |actor, approve| {
            barrier.wait();
            service.handle(actor, decide(approve)).is_ok()
        };
        let (approved, denied) = std::thread::scope(|scope| {
            let approval = scope.spawn(|| decide_at_once(alice.clone(), true));
            let denial = scope.spawn(|| decide_at_once(bob.clone(), false));
            (approval.join().unwrap(), denial.join().unwrap())
        });
        assert_ne!(approved, denied);
        let status =
            json!({"workspace_action":"request_status","workspace_id":workspace,"request_id":id});
        drop(service);
        let service = WorkspaceService::load(directory.clone(), devices).unwrap();
        let result = service.handle(guest.clone(), status).unwrap();
        assert_eq!(
            result["status"],
            if approved { "approved" } else { "denied" }
        );
        assert_eq!(
            service.handle(alice.clone(), inbox).unwrap()["request_by_id"],
            json!({})
        );

        let linked = service
            .handle(guest.clone(), key_link(&key, false, true))
            .unwrap();
        assert_eq!(linked["workspace_id"], workspace);
        let status = json!({"workspace_action":"link_status","workspace_id":workspace});
        assert_eq!(
            service.handle(guest.clone(), status.clone()).unwrap()["access"],
            access
        );
        let next_key = uuid::Uuid::new_v4().to_string();
        let verifier = format!("{:x}", Sha256::digest(next_key.as_bytes()));
        service.handle(bob.clone(), json!({"workspace_action":"replace_secret_key","workspace_id":workspace,"recovery_verifier":verifier})).unwrap();
        assert!(
            service
                .handle(guest.clone(), key_link(&key, true, true))
                .is_err()
        );
        assert_eq!(
            service.handle(guest.clone(), status).unwrap()["access"],
            access
        );
        service
            .handle(guest, key_link(&next_key, true, true))
            .unwrap();
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn offline_requester_observes_saved_decisions_after_the_approval_window() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&directory).unwrap();
        let devices = crate::devices::device_with_kind("review service", false);
        let load = || WorkspaceService::load(directory.clone(), devices.clone()).unwrap();
        let device = |id: &str| Target {
            id: id.into(),
            name: id.into(),
        };
        let admin = device("workspace admin");
        let workspace = uuid::Uuid::new_v4().to_string();
        let service = load();
        service.handle(admin.clone(), json!({
            "workspace_action":"create","workspace_id":workspace,"recovery_verifier":"a".repeat(64)
        })).unwrap();

        for (name, decision, expected) in [
            ("approved device", Some(true), "approved"),
            ("denied device", Some(false), "denied"),
            ("waiting device", None, "expired"),
        ] {
            let requester = device(name);
            let service = load();
            let request = service
                .handle(
                    requester.clone(),
                    begin_invite(
                        &service,
                        &admin,
                        &workspace,
                        json!({"admin":true,"tool":false}),
                    ),
                )
                .unwrap();
            let id = request["request_id"].as_str().unwrap();
            drop(service);

            let service = load();
            if let Some(approve) = decision {
                service.handle(admin.clone(), json!({
                    "workspace_action":"decide_link","workspace_id":workspace,"request_id":id,"approve":approve
                })).unwrap();
            }
            service
                .update(|registry| {
                    registry.link_by_id.get_mut(id).unwrap().created =
                        std::time::SystemTime::UNIX_EPOCH;
                    Ok(())
                })
                .unwrap();
            drop(service);

            let service = load();
            let result = service
                .handle(
                    requester,
                    json!({
                        "workspace_action":"request_status","workspace_id":workspace,"request_id":id
                    }),
                )
                .unwrap();
            assert_eq!(result["status"], expected);
        }
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn surviving_admin_links_a_replacement_and_can_remove_each_permission() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&directory).unwrap();
        let devices = crate::devices::device_with_kind("workspace-test", false);
        let service = WorkspaceService::load(directory, devices).unwrap();
        let device = |id: &str| Target {
            id: id.into(),
            name: id.into(),
        };
        let first = device("original Mac");
        let phone = device("phone");
        let replacement = device("replacement Mac");
        let id = uuid::Uuid::new_v4().to_string();
        let verifier = format!("{:x}", Sha256::digest(uuid::Uuid::new_v4().as_bytes()));
        service
            .handle(
                first.clone(),
                json!({"workspace_action":"create","workspace_id":id,"recovery_verifier":verifier}),
            )
            .unwrap();

        let link = |requester: &Target, approver: &Target, tool: bool| {
            let access = json!({"admin":true,"tool":tool});
            let begin = begin_invite(&service, approver, &id, access.clone());
            let pending = service.handle(requester.clone(), begin).unwrap();
            let review = json!({"workspace_action":"pending_links","workspace_id":id});
            let preview = service.handle(approver.clone(), review).unwrap();
            assert_eq!(
                preview["request_by_id"][pending["request_id"].as_str().unwrap()]["device"]["id"],
                requester.id
            );
            let approval = json!({"workspace_action":"decide_link","workspace_id":id,"request_id":pending["request_id"],
                "approve":true});
            assert!(service.handle(requester.clone(), approval.clone()).is_err());
            service.handle(approver.clone(), approval.clone()).unwrap();
            assert!(service.handle(approver.clone(), approval).is_err());
        };
        link(&phone, &first, false);
        drop(first);
        link(&replacement, &phone, true);

        let remove = json!({"workspace_action":"remove_access","workspace_id":id,"device_id":replacement.id,
            "access":{"admin":true,"tool":false}});
        service.handle(phone.clone(), remove).unwrap();
        let list =
            json!({"workspace_action":"request","workspace_id":id,"request":{"action":"list"}});
        assert!(service.handle(replacement.clone(), list).is_err());
        let status = json!({"workspace_action":"link_status","workspace_id":id});
        assert_eq!(
            service.handle(replacement.clone(), status.clone()).unwrap()["access"],
            json!({"admin":false,"tool":true})
        );
        let remove = json!({"workspace_action":"remove_access","workspace_id":id,"device_id":replacement.id,
            "access":{"admin":false,"tool":true}});
        service.handle(phone, remove).unwrap();
        assert!(service.handle(replacement, status).unwrap()["access"].is_null());
    }
}

#[cfg(test)]
#[path = "workspace_isolation_tests.rs"]
mod workspace_isolation_tests;
