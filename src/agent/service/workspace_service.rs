use super::central_service::CentralService;
use super::chatgpt::{ChatGptClient, remove_login};
use super::service_store::ServiceStore;
use super::workspace_devices::DeviceChange;
use super::workspace_files::WorkspaceFiles;
use super::workspace_registry::{DeviceAccess, DeviceRequest, Workspace, WorkspaceRegistry};
use crate::devices::{DeviceService, WorkspaceTools};
use crate::protocol::Target;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};

pub(super) struct WorkspaceService {
    registry: Arc<RwLock<WorkspaceRegistry>>,
    last_contact: Mutex<HashMap<(String, String), u64>>,
    service_by_id: Mutex<HashMap<String, Arc<CentralService>>>,
    /// A workspace's chats and clients share one record of its tool calls.
    tools_by_id: Mutex<HashMap<String, Arc<WorkspaceTools>>>,
    devices: Arc<DeviceService>,
    files: WorkspaceFiles,
}

impl WorkspaceService {
    pub fn load(directory: &Path, devices: Arc<DeviceService>) -> io::Result<Self> {
        let files = WorkspaceFiles::new(directory);
        let registry = files.load()?;
        Ok(Self {
            registry: Arc::new(RwLock::new(registry)),
            last_contact: Mutex::default(),
            service_by_id: Mutex::default(),
            tools_by_id: Mutex::default(),
            files,
            devices,
        })
    }

    /// Removes the ChatGPT logins of workspaces that no longer exist.
    pub fn remove_leftover_logins(&self, saved_logins: Vec<String>) -> io::Result<()> {
        for id in saved_logins {
            // Hold the registry so a new workspace cannot sign in during the check.
            let registry = self.registry.read().unwrap();
            if !registry.workspace_by_id.contains_key(&id) {
                remove_login(&id)?;
            }
        }
        Ok(())
    }

    /// Someone can delete a workspace folder while the service runs. Treat that as deleting
    /// the workspace instead of serving it from memory.
    fn forget_deleted(&self) -> io::Result<()> {
        let mut deleted = Vec::new();
        for id in self.registry.read().unwrap().workspace_by_id.keys() {
            if !self.files.exists(id)? {
                deleted.push(id.clone());
            }
        }
        if deleted.is_empty() {
            return Ok(());
        }
        for id in deleted {
            self.registry.write().unwrap().workspace_by_id.remove(&id);
            self.service_by_id.lock().unwrap().remove(&id);
            self.tools_by_id.lock().unwrap().remove(&id);
            if let Err(error) = remove_login(&id) {
                eprintln!("Could not remove the ChatGPT login for workspace {id}: {error}");
            }
        }
        self.close_unused_links();
        Ok(())
    }

    /// Only a Mac with Tool access in some workspace stays connected.
    fn close_unused_links(&self) {
        let registry = self.registry.read().unwrap();
        self.devices
            .close_links_without(|device| registry.has_tool_anywhere(device));
    }

    pub fn handle(&self, sender: Target, request: Value) -> io::Result<Value> {
        self.forget_deleted()?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        if let Some(workspace_id) = request["workspace_id"].as_str() {
            let registry = self.registry.read().unwrap();
            let member = registry
                .workspace_by_id
                .get(workspace_id)
                .is_some_and(|workspace| workspace.device_by_id.contains_key(&sender.id));
            if member {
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
                let mut memberships = Vec::new();
                let mut contact = self.last_contact.lock().unwrap();
                for (id, workspace) in &registry.workspace_by_id {
                    let Some(device) = workspace.device_by_id.get(&sender.id) else {
                        continue;
                    };
                    contact.insert((id.clone(), sender.id.clone()), now);
                    memberships.push(json!({
                        "id": id,
                        "name": workspace.name,
                        "admin": device.access.admin,
                        "tool": device.access.tool,
                        "device_name": device.name
                    }));
                }
                drop(contact);

                let mut pending_requests = Vec::new();
                for (workspace_id, workspace) in &registry.workspace_by_id {
                    for (id, request) in &workspace.device_request_by_id {
                        if request.device.id != sender.id || !request.pending(now) {
                            continue;
                        }
                        pending_requests.push(json!({
                            "id": id,
                            "workspace_id": workspace_id,
                            "name": workspace.name,
                            "expires_at": request.expires_at
                        }));
                    }
                }

                Ok(json!({
                    "pending_requests": pending_requests,
                    "workspace_list": ids,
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
                            && existing.secret_key_hash == recovery_verifier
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
                        secret_key_hash: recovery_verifier,
                        chatgpt_host_id: format!("urn:uuid:{}", uuid::Uuid::new_v4()),
                        ..Default::default()
                    };
                    workspace.grant_access(&sender, &first_admin);
                    registry.workspace_by_id.insert(id.clone(), workspace);
                    Ok(())
                })?;
                Ok(json!({"workspace_id": id}))
            }
            WorkspaceRequest::LinkWithKey { secret_key, access } => {
                access.validate()?;
                let mut workspace_id = String::new();
                self.update(|registry| {
                    let mut matches = registry
                        .workspace_by_id
                        .iter_mut()
                        .filter(|(_, workspace)| workspace.key_matches(&secret_key));
                    let (id, workspace) = matches.next().ok_or_else(denied)?;
                    if matches.next().is_some() {
                        return Err(denied());
                    }
                    workspace_id = id.clone();
                    workspace.grant_access(&sender, &access);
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
                    workspace.secret_key_hash = recovery_verifier;
                    Ok(())
                })?;
                Ok(json!({"replaced":true}))
            }
            WorkspaceRequest::CreateInvite {
                workspace_id,
                access,
            } => self.update(|registry| {
                let workspace = registry.admin_workspace_mut(&workspace_id, &sender.id)?;
                let invites = &mut workspace.invite_by_id;
                if let Some((id, _)) = invites.iter().find(|(_, offered)| **offered == access) {
                    return Ok(json!({"invite_id": id}));
                }

                let id = uuid::Uuid::new_v4().to_string();
                invites.insert(id.clone(), access);
                Ok(json!({"invite_id": id}))
            }),
            WorkspaceRequest::PreviewInvite { invite_id } => {
                let registry = self.registry.read().unwrap();
                let preview = registry.workspace_by_id.values().find_map(|workspace| {
                    let access = workspace.invite_by_id.get(&invite_id)?;
                    Some(workspace.join_preview(access))
                });
                Ok(json!({"workspace": preview}))
            }
            WorkspaceRequest::PreviewRecovery { recovery_verifier } => {
                validate_verifier(&recovery_verifier)?;
                let registry = self.registry.read().unwrap();
                let preview = registry
                    .workspace_by_id
                    .values()
                    .find(|workspace| workspace.secret_key_hash == recovery_verifier)
                    .map(|workspace| {
                        workspace.join_preview(&DeviceAccess {
                            admin: true,
                            tool: false,
                        })
                    });
                Ok(json!({"workspace": preview}))
            }
            WorkspaceRequest::BeginLink { invite_id } => self.update(|registry| {
                let waiting = registry
                    .workspace_by_id
                    .values()
                    .flat_map(|workspace| workspace.device_request_by_id.values())
                    .filter(|request| request.pending(now))
                    .count();
                let (workspace_id, workspace) = registry
                    .workspace_by_id
                    .iter_mut()
                    .find(|(_, workspace)| workspace.invite_by_id.contains_key(&invite_id))
                    .ok_or_else(denied)?;
                let access = workspace.invite_by_id[&invite_id].clone();

                let requests = &mut workspace.device_request_by_id;
                requests.retain(|_, request| now < request.expires_at);
                let already_linked = workspace
                    .device_by_id
                    .get(&sender.id)
                    .is_some_and(|device| {
                        (!access.admin || device.access.admin)
                            && (!access.tool || device.access.tool)
                    });
                if already_linked {
                    return Ok(json!({"status":"approved","workspace_id":workspace_id}));
                }
                if let Some((id, request)) = requests.iter().find(|(_, request)| {
                    request.device.id == sender.id
                        && request.access == access
                        && request.pending(now)
                }) {
                    return Ok(json!({"request_id":id,"expires_at":request.expires_at}));
                }
                requests.retain(|_, request| request.device.id != sender.id);
                if waiting >= 512 {
                    return Err(io::Error::other(
                        "Too many pending requests. Try again later.",
                    ));
                }
                let id = uuid::Uuid::new_v4().to_string();
                let expires_at = now + 600;
                let request = DeviceRequest {
                    device: sender,
                    access,
                    approved: None,
                    expires_at,
                };
                requests.insert(id.clone(), request);
                Ok(json!({"request_id":id,"expires_at":expires_at}))
            }),
            WorkspaceRequest::CancelLink {
                workspace_id,
                request_id,
            } => {
                self.update(|registry| {
                    let Some(workspace) = registry.workspace_by_id.get_mut(&workspace_id) else {
                        return Ok(());
                    };
                    let requests = &mut workspace.device_request_by_id;
                    if let Some(request) = requests.get(&request_id) {
                        if request.device.id != sender.id {
                            return Err(denied());
                        }
                        if request.approved == Some(true) {
                            return Err(io::Error::other("Access was already approved."));
                        }
                        requests.remove(&request_id);
                    }
                    Ok(())
                })?;
                Ok(json!({}))
            }
            WorkspaceRequest::DecideLink {
                workspace_id,
                request_id,
                approve,
            } => {
                self.update(|registry| {
                    let workspace = registry.admin_workspace_mut(&workspace_id, &sender.id)?;
                    let request = workspace
                        .device_request_by_id
                        .get_mut(&request_id)
                        .filter(|request| request.pending(now))
                        .ok_or_else(|| io::Error::other("This request is no longer pending."))?;
                    request.approved = Some(approve);
                    if approve {
                        let request = request.clone();
                        workspace.grant_access(&request.device, &request.access);
                    }
                    Ok(())
                })?;
                Ok(json!({}))
            }
            WorkspaceRequest::UpdateDevice {
                workspace_id,
                change,
            } => self.update(|registry| {
                let workspace = registry.admin_workspace_mut(&workspace_id, &sender.id)?;
                workspace.update_device(change)
            }),
            WorkspaceRequest::RemoveAccess {
                workspace_id,
                device_id,
                access,
                recovery_key,
            } => {
                self.update(|registry| {
                    let workspace = registry.admin_workspace_mut(&workspace_id, &sender.id)?;
                    if access.admin && workspace.last_admin(&device_id) {
                        let key = recovery_key.as_ref().ok_or_else(|| {
                            io::Error::other(
                                "Verify your secret key before removing the last admin",
                            )
                        })?;
                        if !workspace.key_matches(key) {
                            return Err(denied());
                        }
                    }
                    if let Some(device) = workspace.device_by_id.get_mut(&device_id) {
                        device.access.admin &= !access.admin;
                        device.access.tool &= !access.tool;
                        if device.access == DeviceAccess::default() {
                            workspace.device_by_id.remove(&device_id);
                        }
                    }
                    workspace
                        .device_request_by_id
                        .retain(|_, request| request.device.id != device_id);
                    Ok(())
                })?;
                Ok(json!({"removed":true}))
            }
            WorkspaceRequest::ToolAccess => {
                let registry = self.registry.read().unwrap();
                Ok(json!({"allowed": registry.has_tool_anywhere(&sender.id)}))
            }
            WorkspaceRequest::LinkStatus { workspace_id } => {
                let registry = self.registry.read().unwrap();
                let access = registry
                    .workspace_by_id
                    .get(&workspace_id)
                    .and_then(|workspace| workspace.device_by_id.get(&sender.id))
                    .map(|device| &device.access);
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
                    .device_by_id
                    .keys()
                    .filter_map(|id| {
                        let at = contact.get(&(workspace_id.clone(), id.clone()))?;
                        Some((id, *at))
                    })
                    .collect();
                drop(contact);
                let mut access_by_device = BTreeMap::new();
                let mut name_by_device = BTreeMap::new();
                for (id, device) in &workspace.device_by_id {
                    access_by_device.insert(id, &device.access);
                    name_by_device.insert(id, &device.name);
                }
                Ok(json!({
                    "viewer_id":sender.id,
                    "workspace_name":workspace.name,
                    "request_by_id":workspace.pending_requests(now),
                    "access_by_device":access_by_device,
                    "name_by_device":name_by_device,
                    "last_contact_by_device":last_contact_by_device
                }))
            }
            WorkspaceRequest::Clients { workspace_id } => {
                let registry = self.registry.read().unwrap();
                let workspace = registry
                    .workspace_by_id
                    .get(&workspace_id)
                    .filter(|workspace| workspace.is_admin(&sender.id))
                    .ok_or_else(denied)?;
                Ok(json!({"client_by_id":workspace.clients(now)}))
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
        let workspace = registry
            .workspace_by_id
            .get(&id)
            .filter(|workspace| workspace.is_admin(device))
            .ok_or_else(denied)?;
        let mut services = self.service_by_id.lock().unwrap();
        if let Some(service) = services.get(&id) {
            return Ok(service.clone());
        }
        let directory = self.files.folder(&id);
        let store = ServiceStore::load(directory.clone())?;
        let client = ChatGptClient::new(&id, workspace.chatgpt_host_id.clone());
        let devices = self.tools_for(&id);
        let service = Arc::new(CentralService::new(
            Arc::new(store),
            Arc::new(client),
            devices,
        ));
        services.insert(id, service.clone());
        Ok(service)
    }

    /// None when the workspace was deleted.
    pub(super) fn workspace_tools(&self, id: &str) -> Option<NamedTools> {
        self.forget_deleted().ok()?;
        let registry = self.registry.read().unwrap();
        let name = registry.workspace_by_id.get(id)?.name.clone();
        drop(registry);
        let tools = self.tools_for(id);
        Some(NamedTools { name, tools })
    }

    pub(super) fn tool_call_folders(&self) -> io::Result<Vec<PathBuf>> {
        self.files.tool_call_folders()
    }

    fn tools_for(&self, id: &str) -> Arc<WorkspaceTools> {
        let mut tools_by_id = self.tools_by_id.lock().unwrap();
        let tools = tools_by_id.entry(id.into()).or_insert_with(|| {
            let registry = self.registry.clone();
            let workspace_id = id.to_owned();
            let device_list = move || registry.read().unwrap().tool_devices(&workspace_id);
            let registry = self.registry.clone();
            let workspace_id = id.to_owned();
            let send = move |device: &str, send: &mut dyn FnMut() -> io::Result<()>| {
                let registry = registry.read().unwrap();
                if !registry.has_tool(&workspace_id, device) {
                    return Err(denied());
                }
                // Removing access waits for this request to leave, so nothing is sent after it.
                send()
            };
            let folder = self.files.folder(id);
            WorkspaceTools::new(self.devices.clone(), id, &folder, device_list, send)
        });
        tools.clone()
    }

    fn update<T>(
        &self,
        change: impl FnOnce(&mut WorkspaceRegistry) -> io::Result<T>,
    ) -> io::Result<T> {
        let result = self.save_change(change);
        self.close_unused_links();
        result
    }

    fn save_change<T>(
        &self,
        change: impl FnOnce(&mut WorkspaceRegistry) -> io::Result<T>,
    ) -> io::Result<T> {
        let mut current = self.registry.write().unwrap();
        let mut next = current.clone();
        let result = change(&mut next)?;
        for (id, workspace) in next.workspace_by_id {
            match current.workspace_by_id.get(&id) {
                Some(saved) if *saved == workspace => continue,
                Some(_) => self.files.save(&id, &workspace)?,
                None => self.files.create(&id, &workspace)?,
            }
            current.workspace_by_id.insert(id, workspace);
        }
        Ok(result)
    }
}

/// The tools of one workspace, with the name its members gave it.
pub(super) struct NamedTools {
    pub name: String,
    pub tools: Arc<WorkspaceTools>,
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
    fn has_tool(&self, workspace_id: &str, device_id: &str) -> bool {
        self.workspace_by_id
            .get(workspace_id)
            .and_then(|workspace| workspace.device_by_id.get(device_id))
            .is_some_and(|device| device.access.tool)
    }

    fn has_tool_anywhere(&self, device_id: &str) -> bool {
        self.workspace_by_id
            .keys()
            .any(|workspace| self.has_tool(workspace, device_id))
    }

    /// The devices whose tools this workspace can use.
    fn tool_devices(&self, workspace_id: &str) -> Vec<Target> {
        let mut devices = Vec::new();
        if let Some(workspace) = self.workspace_by_id.get(workspace_id) {
            for (id, device) in &workspace.device_by_id {
                if device.access.tool {
                    devices.push(Target {
                        id: id.clone(),
                        name: device.name.clone(),
                    });
                }
            }
        }
        devices
    }

    fn check_distinct_key(&self, id: &str, key_hash: &str) -> io::Result<()> {
        if self
            .workspace_by_id
            .iter()
            .any(|(other, workspace)| other != id && workspace.secret_key_hash == key_hash)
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

    fn pending_requests(&self, now: u64) -> BTreeMap<&str, Value> {
        let mut requests = BTreeMap::new();
        for (id, request) in &self.device_request_by_id {
            if !request.pending(now) {
                continue;
            }
            let listed = json!({
                "device":request.device,
                "access":request.access,
                "expires_at":request.expires_at
            });
            requests.insert(id.as_str(), listed);
        }
        requests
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
    /// Whether the asking device may offer its tools to any workspace.
    ToolAccess,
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
    DecideLink {
        workspace_id: String,
        request_id: String,
        approve: bool,
    },
    UpdateDevice {
        workspace_id: String,
        change: DeviceChange,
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
    Clients {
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
    use sha2::{Digest, Sha256};
    use std::fs;

    #[test]
    fn workspace_membership_protects_saved_conversations_after_restart() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&directory).unwrap();
        let devices = crate::devices::device_with_kind("workspace-test", false);
        let service = WorkspaceService::load(&directory, devices.clone()).unwrap();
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

        let service = WorkspaceService::load(&directory, devices).unwrap();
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
    use sha2::{Digest, Sha256};
    use std::fs;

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
        let load = || WorkspaceService::load(&directory, devices.clone()).unwrap();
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
        let service = WorkspaceService::load(&directory, devices).unwrap();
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

        let workspace_file = service.files.folder(&workspace).join("workspace.json");
        let original = fs::read(&workspace_file).unwrap();
        let preview = json!({"workspace_action":"preview_recovery","recovery_verifier":verifier});
        let reply = service.handle(guest.clone(), preview).unwrap();
        assert_eq!(reply["workspace"]["admin"], true);
        assert_eq!(reply["workspace"]["tool"], false);
        let unknown = json!({"workspace_action":"preview_invite","invite_id":workspace});
        assert!(service.handle(guest.clone(), unknown).unwrap()["workspace"].is_null());
        assert_eq!(fs::read(&workspace_file).unwrap(), original);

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
            let workspace = registry.workspace_by_id.get_mut(&workspace).unwrap();
            workspace
                .device_request_by_id
                .get_mut(id)
                .unwrap()
                .expires_at = 0;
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
        let service = WorkspaceService::load(&directory, devices).unwrap();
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
        let pending = service.handle(guest.clone(), begin.clone()).unwrap();
        let devices = service.devices.clone();
        drop(service);
        let service = WorkspaceService::load(&directory, devices.clone()).unwrap();
        assert_eq!(
            service.handle(guest.clone(), begin.clone()).unwrap(),
            pending
        );
        let id = pending["request_id"].as_str().unwrap();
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
        drop(service);
        let service = WorkspaceService::load(&directory, devices).unwrap();
        let memberships = json!({"workspace_action":"memberships"});
        let result = service.handle(guest.clone(), memberships).unwrap();
        assert_eq!(result["memberships"] != json!([]), approved);
        assert_eq!(result["pending_requests"], json!([]));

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
    fn surviving_admin_links_a_replacement_and_can_remove_each_permission() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&directory).unwrap();
        let devices = crate::devices::device_with_kind("workspace-test", false);
        let service = WorkspaceService::load(&directory, devices).unwrap();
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
#[path = "workspace_files_test.rs"]
mod workspace_files_test;

#[cfg(test)]
#[path = "workspace_isolation_tests.rs"]
mod workspace_isolation_tests;
