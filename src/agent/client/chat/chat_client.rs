use super::message_delivery::{Delivery, DeliveryRequest, MessageDelivery};
use crate::devices::ToolConnection;
use crate::protocol::ToolName;
use crate::protocol::{ConversationRecord, ConversationResponse, ConversationView, ServiceListing};
use crate::protocol::{Entry, Target};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub(crate) struct ChatClient {
    devices: Arc<ToolConnection>,
    directory: PathBuf,
    selection: Mutex<Selection>,
    cached: Mutex<Cached>,
    revision: AtomicU64,
    sending: Mutex<()>,
    delivery: MessageDelivery,
    service_list: Mutex<Vec<Target>>,
    leaving: Mutex<()>,
}

impl ChatClient {
    pub fn load(devices: Arc<ToolConnection>, directory: PathBuf) -> io::Result<Arc<Self>> {
        fs::create_dir_all(&directory)?;
        let selection = match fs::read(directory.join("selection.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Selection::default(),
            Err(error) => return Err(error),
        };
        let delivery = MessageDelivery::load(directory.join("pending_message.json"))?;
        let client = Arc::new(Self {
            delivery,
            devices,
            directory,
            selection: Mutex::new(selection),
            cached: Mutex::new(Cached::default()),
            revision: AtomicU64::new(0),
            sending: Mutex::new(()),
            service_list: Mutex::new(Vec::new()),
            leaving: Mutex::new(()),
        });
        let weak = Arc::downgrade(&client);
        std::thread::spawn(move || {
            while let Some(client) = weak.upgrade() {
                let revision = client.revision.load(Ordering::Relaxed);
                if let Err(error) = client.refresh() {
                    let mut cached = client.cached.lock().unwrap();
                    if client.revision.load(Ordering::Relaxed) == revision {
                        cached.conversation.status = format!("Disconnected. {error}");
                        client.revision.fetch_add(1, Ordering::Relaxed);
                    }
                }
                drop(client);
                std::thread::sleep(Duration::from_secs(1));
            }
        });
        let weak = Arc::downgrade(&client);
        std::thread::spawn(move || {
            while let Some(client) = weak.upgrade() {
                client.retry_departures();
                client.discover_services();
                drop(client);
                std::thread::sleep(Duration::from_secs(15));
            }
        });
        Ok(client)
    }

    pub fn service_list(&self) -> Vec<Target> {
        self.service_list.lock().unwrap().clone()
    }

    pub fn connect(&self, host: String) -> io::Result<()> {
        if self.pending_departures()?.contains(&host) {
            return Err(io::Error::other(
                "Finish removing this device before linking it again.",
            ));
        }
        self.request_at(&host, json!({"action":"list"}))?;
        let mut selection = self.selection.lock().unwrap();
        let next = Selection {
            host,
            conversation: String::new(),
        };
        self.save_selection(&next)?;
        if selection.host != next.host {
            let mut cached = self.cached.lock().unwrap();
            *cached = Cached::default();
            self.revision.fetch_add(1, Ordering::Relaxed);
        }
        *selection = next;
        drop(selection);
        self.refresh()
    }

    pub(crate) fn workspace_action(
        &self,
        host: Option<String>,
        request: Value,
    ) -> io::Result<Value> {
        let selected = self.selection.lock().unwrap().host.clone();
        let service = match host
            .as_deref()
            .or_else(|| (!selected.is_empty()).then_some(selected.as_str()))
        {
            Some(connection) => connection.split('/').next().unwrap().to_owned(),
            None if self.devices.configured_service_id()?.is_some() => {
                self.devices.configured_service_id()?.unwrap()
            }
            None => {
                let mut services = self.devices.target_list().into_iter().filter(|target| {
                    self.devices.info(&target.id).is_ok_and(|info| {
                        info["tool_list"]
                            .as_array()
                            .is_some_and(|list| list.iter().any(|tool| tool == "conversations"))
                    })
                });
                let only = services
                    .next()
                    .ok_or_else(|| io::Error::other("Workspace service unavailable"))?;
                if services.next().is_some() {
                    return Err(io::Error::other("Choose the configured workspace service"));
                }
                only.id
            }
        };
        #[cfg(not(target_os = "ios"))]
        if request["workspace_action"] == "finish_tool_setup" {
            let workspace = request["workspace_id"]
                .as_str()
                .ok_or_else(|| io::Error::other("Missing workspace ID"))?;
            self.devices.activate_workspace_tools(&service, workspace)?;
            return Ok(json!({"service_id":service}));
        }
        let mut response = self.devices.service_request(&service, request)?;
        response["service_id"] = json!(service);
        Ok(response)
    }

    pub fn conversation_list(&self) -> Vec<ConversationRecord> {
        self.cached.lock().unwrap().conversation_list.clone()
    }

    pub fn select(&self, id: String) -> io::Result<()> {
        let mut selection = self.selection.lock().unwrap();
        selection.conversation = id;
        self.save_selection(&selection)?;
        drop(selection);
        self.refresh()
    }

    pub fn create(&self) -> io::Result<()> {
        let host = self.service_host()?;
        self.migrate_pending_create(&host)?;
        let sending = self.sending.lock().unwrap();
        let (service, workspace) = host
            .split_once('/')
            .ok_or_else(|| io::Error::other("Choose a workspace"))?;
        validate_connection(service, workspace)?;
        let directory = self.directory.join("workspaces").join(&host);
        fs::create_dir_all(&directory)?;
        let path = directory.join("pending_create.json");
        let pending = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<Value>(&bytes)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                json!({"host":host, "id":uuid::Uuid::new_v4().to_string()})
            }
            Err(error) => return Err(error),
        };
        if pending["host"] != host {
            return Err(io::Error::other(
                "Reconnect to the previous service to finish creating its conversation.",
            ));
        }
        save_json(&path, &pending)?;
        let id = pending["id"]
            .as_str()
            .ok_or_else(|| io::Error::other("Invalid pending conversation"))?;
        uuid::Uuid::parse_str(id).map_err(io::Error::other)?;
        let title = crate::protocol::default_title(id);
        self.request_at(&host, json!({"action":"create", "id":id, "title":title}))?;
        {
            let mut selection = self.selection.lock().unwrap();
            if selection.host == host {
                let next = Selection {
                    host,
                    conversation: id.into(),
                };
                self.save_selection(&next)?;
                *selection = next;
            }
        }
        fs::remove_file(path)?;
        drop(sending);
        self.refresh()
    }

    pub fn view(&self) -> ConversationView {
        self.cached.lock().unwrap().conversation.clone()
    }
    pub fn running(&self) -> bool {
        self.cached.lock().unwrap().running
    }
    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Relaxed)
    }
    pub fn target_list(&self) -> Vec<Target> {
        self.cached.lock().unwrap().target_list.clone()
    }
    pub fn available_target_list(&self) -> Vec<Target> {
        self.cached.lock().unwrap().available_target_list.clone()
    }
    pub fn default_target_list(&self) -> Vec<String> {
        self.cached.lock().unwrap().default_target_list.clone()
    }

    pub fn model_settings(&self) -> crate::protocol::ModelSettings {
        self.cached.lock().unwrap().model_settings.clone()
    }

    pub fn model_option_list(&self) -> io::Result<Vec<crate::protocol::ModelOption>> {
        let response = self.request(json!({"action":"model_options"}))?;
        serde_json::from_value(response["model_option_list"].clone()).map_err(io::Error::other)
    }

    pub fn set_model_settings(&self, settings: crate::protocol::ModelSettings) -> io::Result<()> {
        self.request(json!({"action":"set_model_defaults", "settings":settings}))?;
        self.refresh()
    }

    pub fn set_conversation_model(
        &self,
        service: &str,
        id: &str,
        settings: crate::protocol::ModelSettings,
    ) -> io::Result<()> {
        self.request_at(
            service,
            json!({"action":"set_conversation_model", "id":id, "settings":settings}),
        )?;
        self.refresh()
    }

    pub fn set_targets(&self, target_list: Vec<String>, defaults: bool) -> io::Result<()> {
        let action = if defaults {
            "set_defaults"
        } else {
            "set_targets"
        };
        let mut request = json!({"action":action, "target_list":target_list});
        if !defaults {
            request["id"] = self.selection.lock().unwrap().conversation.clone().into();
        }
        self.request(request)?;
        self.refresh()
    }

    pub fn set_conversation_targets(
        &self,
        service: &str,
        id: &str,
        target_list: Vec<String>,
    ) -> io::Result<()> {
        self.request_at(
            service,
            json!({"action":"set_targets", "id":id, "target_list":target_list}),
        )?;
        self.refresh()
    }

    pub fn start(
        &self,
        service_host: String,
        conversation_id: String,
        message_id: String,
        prompt: String,
        settings: crate::protocol::ModelSettings,
    ) -> io::Result<String> {
        let _sending = self.sending.lock().unwrap();
        let id = &conversation_id;
        if id.is_empty() {
            return Err(io::Error::other("Create or open a conversation first."));
        }
        let delivery = self.delivery.begin(Delivery {
            service_host: service_host.clone(),
            request: DeliveryRequest {
                action: "send".into(),
                id: conversation_id.clone(),
                message_id,
                prompt,
                settings,
            },
            failure: None,
        })?;
        let result = (|| {
            let request = serde_json::to_value(&delivery.request)?;
            let response = self.request_at(&service_host, request)?;
            if response["accepted"] != true {
                return Err(io::Error::other(
                    response["error"]
                        .as_str()
                        .unwrap_or("Message was not accepted."),
                ));
            }
            self.delivery.discard_for(&service_host)
        })();
        if let Err(error) = result {
            self.delivery.failed(&service_host, &error);
            return Err(error);
        }
        let message_id = delivery.request.message_id;
        let prompt = delivery.request.prompt;
        let settings = delivery.request.settings;
        let selection = self.selection.lock().unwrap();
        if selection.host == service_host && selection.conversation == conversation_id {
            let mut cached = self.cached.lock().unwrap();
            if cached.conversation.id == conversation_id {
                let already_visible = cached
                    .conversation
                    .entry_list
                    .iter()
                    .any(|entry| entry.message_id.as_deref() == Some(&message_id));
                if !already_visible {
                    let mut entry = Entry::text("You", prompt);
                    entry.message_id = Some(message_id.clone());
                    entry.sender = Some(self.devices.local_device());
                    cached.conversation.entry_list.push(entry);
                    if !settings.model.is_empty() {
                        cached.conversation.model = settings.model;
                        cached.conversation.reasoning_effort = settings.reasoning_effort;
                    }
                    cached.conversation.status = "Running".into();
                    cached.running = true;
                    self.revision.fetch_add(1, Ordering::Relaxed);
                }
            }
        }
        Ok(message_id)
    }

    pub fn prepare_delivery(&self, delivery: Delivery) -> io::Result<Value> {
        if delivery.service_host.is_empty() || delivery.request.id.is_empty() {
            return Err(io::Error::other("Create or open a conversation first."));
        }
        self.delivery.begin(delivery)?;
        Ok(self.pending_delivery())
    }

    pub fn pending_delivery(&self) -> Value {
        let host = self.selection.lock().unwrap().host.clone();
        match self.delivery.pending(&host) {
            Some(delivery) => {
                json!({
                    "service": delivery.service_host,
                    "conversation_id": delivery.request.id,
                    "message_id": delivery.request.message_id,
                    "prompt": delivery.request.prompt,
                    "settings": delivery.request.settings,
                    "failure": delivery.failure,
                })
            }
            _ => Value::Null,
        }
    }

    pub fn retry_delivery(&self) -> io::Result<String> {
        let delivery = self
            .delivery
            .pending(&self.service_host()?)
            .ok_or_else(|| io::Error::other("No message is waiting for retry."))?;
        self.start(
            delivery.service_host,
            delivery.request.id,
            delivery.request.message_id,
            delivery.request.prompt,
            delivery.request.settings,
        )
    }

    fn discover_services(&self) {
        let configured = self.devices.configured_service_id().ok().flatten();
        let mut service_ids: Vec<String> = configured.iter().cloned().collect();
        for target in self.devices.target_list() {
            if configured.as_ref() == Some(&target.id)
                || target.id == self.devices.local_device().id
            {
                continue;
            }
            let supports_chats = self.devices.info(&target.id).is_ok_and(|info| {
                info["tool_list"].as_array().is_some_and(|list| {
                    list.iter()
                        .any(|tool| tool == ToolName::Conversations.as_str())
                })
            });
            if supports_chats {
                service_ids.push(target.id);
            }
        }

        let mut service_list = Vec::new();
        for service in service_ids {
            let Ok(memberships) = self
                .devices
                .service_request(&service, json!({"workspace_action":"memberships"}))
            else {
                continue;
            };
            if let Some(ids) = memberships["workspace_list"].as_array() {
                for id in ids.iter().filter_map(Value::as_str) {
                    if validate_connection(&service, id).is_ok() {
                        service_list.push(Target {
                            id: format!("{service}/{id}"),
                            name: format!("Workspace {}", &id[..8]),
                        });
                    }
                }
            }
        }
        if let Ok(pending) = self.pending_departures() {
            service_list.retain(|item| !pending.contains(&item.id));
            *self.service_list.lock().unwrap() = service_list;
        }
    }

    fn refresh(&self) -> io::Result<()> {
        let revision = self.revision.load(Ordering::Relaxed);
        let selection = self.selection.lock().unwrap().clone();
        if selection.host.is_empty() {
            return Err(io::Error::other("Choose a paired central service."));
        }
        if self.pending_departures()?.contains(&selection.host) {
            return self.forget_workspace(&selection.host);
        }
        if !selection.host.contains('/') {
            let host = self.migrated_connection(&selection.host)?;
            let mut current = self.selection.lock().unwrap();
            if current.host == selection.host {
                self.delivery.migrate_connection(&selection.host, &host)?;
                let next = Selection {
                    host,
                    conversation: current.conversation.clone(),
                };
                self.save_selection(&next)?;
                *current = next;
            }
            return Ok(());
        }
        self.migrate_pending_create(&selection.host)?;
        let listed = match self.request_at(&selection.host, json!({"action":"list"})) {
            Ok(listed) => listed,
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                self.forget_workspace(&selection.host)?;
                return Ok(());
            }
            Err(error) => return Err(error),
        };
        let listed: ServiceListing = serde_json::from_value(listed)?;
        let conversation_list = listed.conversation_list;
        if selection.conversation.is_empty()
            && let Some(id) = conversation_list.first().map(|record| record.id.as_str())
        {
            let mut current = self.selection.lock().unwrap();
            if current.host != selection.host || !current.conversation.is_empty() {
                return Ok(());
            }
            current.conversation = id.into();
            self.save_selection(&current)?;
        }
        let id = {
            let current = self.selection.lock().unwrap();
            if current.host != selection.host {
                return Ok(());
            }
            current.conversation.clone()
        };
        let mut cached = Cached {
            conversation_list,
            available_target_list: listed.target_list,
            default_target_list: listed.default_target_list,
            model_settings: listed.model_settings,
            ..Default::default()
        };
        if !id.is_empty() {
            let cache = self.directory.join("workspaces").join(&selection.host);
            fs::create_dir_all(&cache)?;
            let known_image_list: Vec<String> = fs::read_dir(&cache)?
                .flatten()
                .filter_map(|entry| entry.file_name().into_string().ok())
                .filter(|name| name.ends_with(".jpg"))
                .collect();
            let result = self.request_at(
                &selection.host,
                json!({"action":"get", "id":id, "known_image_list":known_image_list}),
            )?;
            let result: ConversationResponse = serde_json::from_value(result)?;
            cached.conversation = result.conversation;
            cached.running = result.running;
            cached.target_list = result.target_list;
            for entry in &mut cached.conversation.entry_list {
                if let Some(name) = &entry.image {
                    let name = name
                        .to_str()
                        .ok_or_else(|| io::Error::other("Invalid image name"))?;
                    let image_id = name
                        .strip_suffix(".jpg")
                        .ok_or_else(|| io::Error::other("Invalid image extension"))?;
                    uuid::Uuid::parse_str(image_id).map_err(io::Error::other)?;
                    let path = cache.join(name);
                    if !path.exists() {
                        let encoded = result
                            .image_by_id
                            .get(name)
                            .ok_or_else(|| io::Error::other("Missing screenshot"))?;
                        fs::write(
                            &path,
                            base64::engine::general_purpose::STANDARD
                                .decode(encoded)
                                .map_err(io::Error::other)?,
                        )?;
                    }
                    entry.image = Some(path);
                }
            }
        } else {
            cached.conversation.status = "Connected. Create a conversation.".into();
        }
        let current = self.selection.lock().unwrap();
        if current.host == selection.host
            && current.conversation == id
            && self.revision.load(Ordering::Relaxed) == revision
        {
            *self.cached.lock().unwrap() = cached;
            self.revision.fetch_add(1, Ordering::Relaxed);
        }
        Ok(())
    }

    pub(crate) fn service_host(&self) -> io::Result<String> {
        let host = self.selection.lock().unwrap().host.clone();
        if host.is_empty() {
            return Err(io::Error::other("Choose a central service first."));
        }
        Ok(host)
    }

    pub(crate) fn request_at(&self, host: &str, request: Value) -> io::Result<Value> {
        let migrated;
        let connection = if host.contains('/') {
            host
        } else {
            migrated = self.migrated_connection(host)?;
            &migrated
        };
        let (service, workspace) = connection
            .split_once('/')
            .ok_or_else(|| io::Error::other("Choose a workspace"))?;
        validate_connection(service, workspace)?;
        self.devices.service_request(
            service,
            json!({
                "workspace_action":"request","workspace_id":workspace,"request":request
            }),
        )
    }

    fn migrated_connection(&self, host: &str) -> io::Result<String> {
        let membership = self
            .devices
            .service_request(host, json!({"workspace_action":"memberships"}))?;
        let id = membership["migrated_workspace_id"]
            .as_str()
            .ok_or_else(|| io::Error::other("Link this device to a workspace."))?;
        validate_connection(host, id)?;
        Ok(format!("{host}/{id}"))
    }

    pub(crate) fn request(&self, request: Value) -> io::Result<Value> {
        let host = self.selection.lock().unwrap().host.clone();
        if host.is_empty() {
            return Err(io::Error::other("Choose a central service first."));
        }
        self.request_at(&host, request)
    }

    pub(crate) fn pending_departures(&self) -> io::Result<Vec<String>> {
        let directory = self.directory.join("departures");
        let entries = match fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let mut connections = Vec::new();
        for entry in entries {
            let path = entry?.path();
            if path.extension().is_some_and(|ext| ext == "json") {
                connections.push(serde_json::from_slice(&fs::read(path)?)?);
            }
        }
        Ok(connections)
    }

    pub(crate) fn leave_workspace(
        &self,
        connection: &str,
        recovery_key: Option<String>,
        clear_offline: bool,
    ) -> io::Result<Value> {
        let _leaving = self.leaving.lock().unwrap();
        let (service, id) = connection
            .split_once('/')
            .ok_or_else(|| io::Error::other("Choose a workspace"))?;
        validate_connection(service, id)?;
        let directory = self.directory.join("departures");
        fs::create_dir_all(&directory)?;
        let path = directory.join(format!("{service}-{id}.json"));
        let recovery_key = recovery_key.filter(|key| !key.is_empty());
        let access = json!({"admin":true,"tool":false});
        let result = self.devices.service_request(service, json!({
            "workspace_action":"remove_access","workspace_id":id,"device_id":self.devices.local_device().id,
            "access":access,"recovery_key":recovery_key
        }));
        let confirmed = match result {
            Ok(_) => true,
            Err(error) => {
                // A lost reply or another admin's revocation can leave the grant already removed.
                match self.devices.service_request(
                    service,
                    json!({"workspace_action":"link_status","workspace_id":id}),
                ) {
                    Ok(reply) if reply["access"]["admin"] != true => true,
                    Ok(_) => return Err(error),
                    Err(_) if clear_offline => false,
                    Err(_) => return Ok(json!({"offline":true})),
                }
            }
        };
        save_json(&path, &connection)?;
        self.forget_workspace(connection)?;
        if confirmed {
            fs::remove_file(path)?;
        }
        Ok(json!({"confirmed":confirmed}))
    }

    fn retry_departures(&self) {
        if let Ok(connections) = self.pending_departures() {
            for connection in connections {
                let _ = self.leave_workspace(&connection, None, false);
            }
        }
    }

    fn forget_workspace(&self, connection: &str) -> io::Result<()> {
        let (host, id) = connection
            .split_once('/')
            .ok_or_else(|| io::Error::other("Invalid workspace connection"))?;
        validate_connection(host, id)?;
        self.service_list
            .lock()
            .unwrap()
            .retain(|workspace| workspace.id != connection);
        let mut selection = self.selection.lock().unwrap();
        if selection.host != connection {
            return Ok(());
        }
        let directory = self.directory.join("workspaces").join(connection);
        match fs::remove_dir_all(directory) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        self.delivery.discard_for(connection)?;
        let cleared = Selection::default();
        self.save_selection(&cleared)?;
        *selection = cleared;
        *self.cached.lock().unwrap() = Cached::default();
        self.revision.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    fn migrate_pending_create(&self, connection: &str) -> io::Result<()> {
        let old = self.directory.join("pending_create.json");
        if !old.try_exists()? {
            return Ok(());
        }
        let _sending = self.sending.lock().unwrap();
        let mut pending: Value = match fs::read(&old) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        let host = pending["host"]
            .as_str()
            .ok_or_else(|| io::Error::other("Missing service for pending conversation"))?;
        if host != connection {
            if host.contains('/') || connection.split_once('/').map(|pair| pair.0) != Some(host) {
                return Ok(());
            }
            if self.migrated_connection(host)? != connection {
                return Ok(());
            }
        }
        let (service, workspace) = connection
            .split_once('/')
            .ok_or_else(|| io::Error::other("Choose a workspace"))?;
        validate_connection(service, workspace)?;
        let directory = self.directory.join("workspaces").join(connection);
        fs::create_dir_all(&directory)?;
        let path = directory.join("pending_create.json");
        pending["host"] = json!(connection);
        if path.try_exists()? {
            let existing: Value = serde_json::from_slice(&fs::read(&path)?)?;
            if pending != existing {
                return Err(io::Error::other(
                    "Workspace already has a pending conversation",
                ));
            }
        } else {
            save_json(&path, &pending)?;
        }
        fs::remove_file(old)
    }

    fn save_selection(&self, selection: &Selection) -> io::Result<()> {
        save_json(&self.directory.join("selection.json"), selection)
    }
}

fn validate_connection(service: &str, workspace: &str) -> io::Result<()> {
    if service.len() != 64 || !service.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(io::Error::other("Invalid service identity"));
    }
    uuid::Uuid::parse_str(workspace).map_err(io::Error::other)?;
    Ok(())
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Selection {
    host: String,
    conversation: String,
}

#[derive(Default)]
struct Cached {
    model_settings: crate::protocol::ModelSettings,
    conversation: ConversationView,
    running: bool,
    conversation_list: Vec<ConversationRecord>,
    target_list: Vec<Target>,
    available_target_list: Vec<Target>,
    default_target_list: Vec<String>,
}

pub(super) fn save_json(path: &std::path::Path, value: &impl Serialize) -> io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let temporary = path.with_extension("tmp");
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&temporary)?;
    file.write_all(&serde_json::to_vec(value)?)?;
    file.sync_all()?;
    fs::rename(temporary, path)?;
    fs::File::open(path.parent().unwrap())?.sync_all()
}
