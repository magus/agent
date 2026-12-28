use super::device_pairing::InvitationState;
use crate::devices::device_store::{DeviceStore, save_json};
use crate::devices::device_tools::DeviceTools;
use crate::devices::discovery;
use crate::devices::identity::Identity;
use crate::devices::system_name::system_name;
use crate::devices::tool_store::ToolStore;
#[cfg(not(target_os = "ios"))]
use crate::devices::workspace_link::WorkspaceLinks;
use crate::protocol::Endpoint;
use crate::protocol::Target;
#[cfg(not(target_os = "ios"))]
use crate::protocol::ToolName;
use crate::protocol::certificate_fingerprint;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub(crate) struct DeviceService {
    pub(super) port: u16,
    pub(in crate::devices) identity: Identity,
    pub(super) store: Mutex<DeviceStore>,
    #[cfg(not(target_os = "ios"))]
    pub(super) transfers: std::sync::RwLock<()>,
    /// The Macs that workspaces can use now.
    #[cfg(not(target_os = "ios"))]
    pub(in crate::devices) links: WorkspaceLinks,
    /// The workspace service has no file here. Each workspace saves its own devices.
    pub(super) store_path: Option<PathBuf>,
    pub(super) invitation_by_secret: Mutex<HashMap<String, InvitationState>>,
    pub(super) pending_by_id: Mutex<HashMap<String, Endpoint>>,
    pub(super) listening: Mutex<Option<SocketAddr>>,
    pub(super) candidate_by_id: Mutex<HashMap<String, discovery::Candidate>>,
    pub(super) status_by_id: Mutex<HashMap<String, String>>,
    pub(super) connection_status: Mutex<String>,
    /// Only a Mac that runs tools keeps a record of their requests.
    pub(in crate::devices) tools: Option<Arc<ToolStore>>,
    pub service_handler: Mutex<Option<Arc<ServiceHandler>>>,
}

impl DeviceService {
    #[cfg(not(target_os = "ios"))]
    pub fn load(runtime_dir: PathBuf) -> io::Result<Arc<Self>> {
        let identity = Identity::load()?;
        let id = certificate_fingerprint(&identity.certificate);
        let tools = ToolStore::new(runtime_dir.clone(), id);
        let service = Self::new(Some(runtime_dir), identity, 47321, Some(tools), None)?;
        // A local session never participates in tailnet discovery. The client only dials out.
        if crate::devices::local_service_file().is_none() {
            service.start_discovery();
        }
        service.watch_target_status();
        Ok(service)
    }

    #[cfg(not(target_os = "ios"))]
    pub fn load_central() -> io::Result<Arc<Self>> {
        let identity = Identity::load_named("com.iamnoah.agent.service")?;
        let service = Self::new(None, identity, 47322, None, None)?;
        match crate::devices::local_service_file() {
            Some(path) => {
                service.listen_at((std::net::Ipv4Addr::LOCALHOST, 0).into())?;
                save_json(&path, &service.local_device()?)?;
            }
            None => service.listen_when_tailscale_is_ready(),
        }
        Ok(service)
    }

    #[cfg(target_os = "ios")]
    pub fn load_client(runtime_dir: PathBuf, name: String) -> io::Result<Arc<Self>> {
        let service = Self::new(
            Some(runtime_dir),
            Identity::load()?,
            47321,
            None,
            Some(name),
        )?;
        service.watch_target_status();
        Ok(service)
    }

    fn new(
        directory: Option<PathBuf>,
        identity: Identity,
        port: u16,
        tools: Option<Arc<ToolStore>>,
        client_name: Option<String>,
    ) -> io::Result<Arc<Self>> {
        let store_path = directory.map(|directory| directory.join("devices.json"));
        let mut store = match &store_path {
            Some(path) => DeviceStore::load(path)?,
            None => DeviceStore::default(),
        };
        if !store.name_migrated {
            if !store.name.is_empty() {
                store.name_override = Some(store.name.clone());
            }
            store.name_migrated = true;
        }
        if store.name_override.is_none() {
            store.name = match client_name {
                Some(name) => name,
                None => system_name()?,
            };
        }
        let service = Arc::new(Self {
            port,
            identity,
            store: Mutex::new(store),
            #[cfg(not(target_os = "ios"))]
            transfers: Default::default(),
            #[cfg(not(target_os = "ios"))]
            links: WorkspaceLinks::default(),
            store_path,
            invitation_by_secret: Mutex::new(HashMap::new()),
            pending_by_id: Mutex::new(HashMap::new()),
            listening: Mutex::new(None),
            candidate_by_id: Mutex::new(HashMap::new()),
            status_by_id: Mutex::new(HashMap::new()),
            connection_status: Mutex::new("Finding Tailscale".into()),
            tools,
            service_handler: Mutex::new(None),
        });
        service.save_store(&service.store.lock().unwrap())?;
        Ok(service)
    }

    #[cfg(not(target_os = "ios"))]
    fn start_discovery(self: &Arc<Self>) {
        let service = self.clone();
        std::thread::spawn(move || {
            loop {
                if let Err(error) = service.discover() {
                    *service.connection_status.lock().unwrap() = error.to_string();
                }
                std::thread::sleep(Duration::from_secs(15));
            }
        });
    }

    fn watch_target_status(self: &Arc<Self>) {
        let service = self.clone();
        std::thread::spawn(move || {
            loop {
                service.refresh_target_status();
                std::thread::sleep(Duration::from_secs(2));
            }
        });
    }

    pub(crate) fn runs_tools(&self) -> bool {
        self.tools.is_some()
    }

    pub(in crate::devices) fn tool_store(&self) -> io::Result<&Arc<ToolStore>> {
        self.tools
            .as_ref()
            .ok_or_else(|| io::Error::other("This device does not run tools."))
    }

    pub(super) fn save_store(&self, store: &DeviceStore) -> io::Result<()> {
        match &self.store_path {
            Some(path) => save_json(path, store),
            None => Ok(()),
        }
    }

    pub(crate) fn local_target(&self) -> Target {
        Target {
            id: certificate_fingerprint(&self.identity.certificate),
            name: self.store.lock().unwrap().name.clone(),
        }
    }

    pub(crate) fn target_list(&self) -> Vec<Target> {
        let mut target_list = Vec::new();
        if self.runs_tools() {
            target_list.push(self.local_target());
        }

        let store = self.store.lock().unwrap();
        for peer in &store.peer_list {
            if peer.target {
                target_list.push(Target {
                    id: peer.device.id(),
                    name: peer.display_name().to_owned(),
                });
            }
        }
        target_list
    }

    pub fn snapshot(&self) -> Value {
        let mut candidate_list = self
            .candidate_by_id
            .lock()
            .unwrap()
            .values()
            .cloned()
            .collect::<Vec<_>>();
        candidate_list.sort_by(|first, second| {
            first
                .description
                .device
                .name
                .cmp(&second.description.device.name)
        });
        let mut pending_list = self
            .pending_by_id
            .lock()
            .unwrap()
            .iter()
            .map(|(id, device)| json!({"id": id, "device": device}))
            .collect::<Vec<_>>();
        pending_list
            .sort_by_key(|pending| pending["device"]["name"].as_str().unwrap_or("").to_string());
        let tools = self.device_tools();
        let store = self.store.lock().unwrap();
        json!({"id": certificate_fingerprint(&self.identity.certificate), "name": store.name, "name_override": store.name_override,
            "address": *self.listening.lock().unwrap(), "configured_address": store.address,
            "peer_list": store.peer_list,
            "declined_id_list": store.declined_id_list,
            "candidate_list": candidate_list,
            "status_by_id": *self.status_by_id.lock().unwrap(),
            "connection_status": *self.connection_status.lock().unwrap(),
            "pending_list": pending_list,
            "tool_list": tools.tool_list,
            "unavailable_tools": tools.unavailable_tools})
    }

    pub fn rename_peer(&self, id: &str, name: Option<&str>) -> io::Result<Value> {
        let name = name.map(str::trim);
        if name.is_some_and(|name| {
            name.is_empty() || name.chars().count() > 100 || name.chars().any(char::is_control)
        }) {
            return Err(io::Error::other(
                "Use a device name with 1–100 printable characters",
            ));
        }
        let mut store = self.store.lock().unwrap();
        let mut updated = store.clone();
        let peer = updated
            .peer_list
            .iter_mut()
            .find(|peer| peer.device.id() == id && (peer.target || peer.may_control_us))
            .ok_or_else(|| io::Error::other("Device is no longer registered"))?;
        peer.name_override = name.map(str::to_owned);
        let result = json!({"name":peer.display_name()});
        self.save_store(&updated)?;
        *store = updated;
        Ok(result)
    }

    pub(crate) fn display_targets(&self, mut target_list: Vec<Target>) -> Vec<Target> {
        let store = self.store.lock().unwrap();
        for peer in &store.peer_list {
            if let Some(name) = &peer.name_override {
                let id = peer.device.id();
                if let Some(target) = target_list.iter_mut().find(|target| target.id == id) {
                    target.name.clone_from(name);
                }
            }
        }
        target_list
    }

    pub fn rename(&self, name: String) -> io::Result<Value> {
        let name = name.trim();
        if name.is_empty() || name.len() > 100 {
            return Err(io::Error::other("Use a device name with 1–100 characters"));
        }
        let mut store = self.store.lock().unwrap();
        let mut updated = store.clone();
        updated.name = name.into();
        updated.name_override = Some(name.into());
        updated.name_migrated = true;
        self.save_store(&updated)?;
        *store = updated;
        Ok(json!({"renamed": name}))
    }

    #[cfg(not(target_os = "ios"))]
    pub fn use_system_name(&self) -> io::Result<Value> {
        let name = system_name()?;
        let mut store = self.store.lock().unwrap();
        let mut updated = store.clone();
        updated.name = name.clone();
        updated.name_override = None;
        updated.name_migrated = true;
        self.save_store(&updated)?;
        *store = updated;
        Ok(json!({"name": name}))
    }

    #[cfg(not(target_os = "ios"))]
    pub fn configure(self: &Arc<Self>, address: SocketAddr, name: String) -> io::Result<Value> {
        if name.trim().is_empty() || name.len() > 100 {
            return Err(io::Error::other(
                "Device name must contain 1–100 characters",
            ));
        }
        self.listen(address)?;
        let mut store = self.store.lock().unwrap();
        store.name_override = Some(name.clone());
        store.name_migrated = true;
        store.name = name;
        store.address = Some(address);
        self.save_store(&store)?;
        drop(store);
        Ok(self.snapshot())
    }

    #[cfg(test)]
    pub(crate) fn workspace_device(&self) -> io::Result<Endpoint> {
        self.local_device()
    }

    pub(super) fn local_device(&self) -> io::Result<Endpoint> {
        let store = self.store.lock().unwrap();
        let address = self
            .listening
            .lock()
            .unwrap()
            .ok_or_else(|| io::Error::other("Connect Tailscale before pairing"))?;
        Ok(Endpoint {
            name: store.name.clone(),
            address,
            certificate: self.identity.certificate.clone(),
        })
    }

    pub(in crate::devices) fn device_tools(&self) -> DeviceTools {
        if let Some(tools) = &self.tools {
            return DeviceTools::execution_device(tools.computer_status());
        }

        #[cfg(not(target_os = "ios"))]
        let tool_list = if self.port == 47322 {
            vec![ToolName::Conversations, ToolName::Copy]
        } else {
            vec![ToolName::Copy]
        };
        #[cfg(target_os = "ios")]
        let tool_list = Vec::new();
        DeviceTools {
            tool_list,
            unavailable_tools: json!({}),
        }
    }

    pub(crate) fn unavailable_tools(&self) -> Value {
        self.device_tools().unavailable_tools
    }

    pub(super) fn description(&self) -> io::Result<discovery::Description> {
        Ok(discovery::Description {
            device: self.local_device()?,
            tool_list: self
                .device_tools()
                .tool_list
                .into_iter()
                .map(|name| name.as_str().to_owned())
                .collect(),
        })
    }
}

pub(crate) type ServiceHandler = dyn Fn(Target, Value) -> io::Result<Value> + Send + Sync;
