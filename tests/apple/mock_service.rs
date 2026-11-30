use super::{ServiceStore, chat::Conversation};
use crate::devices::{DeviceStore, Peer, loopback_workspace_service};
use crate::protocol::{
    ConversationResponse, ConversationView, Entry, ServiceListing, ServiceRequest, Target,
};
use serde_json::{Value, json};
use std::{fs, io, path::Path};
use uuid::Uuid;

pub(super) struct Request<'a> {
    pub second: &'a crate::protocol::ConversationRecord,
    pub chat_id: &'a str,
    pub other_workspace: bool,
    pub operation: &'a ServiceRequest,
}

#[derive(Default)]
pub(super) struct Workspaces {
    pub first: String,
    pub other: String,
}

pub(super) fn start(
    home: &Path,
    view: impl Fn(&Target) -> ConversationView + Send + Sync + 'static,
    respond: impl Fn(Request<'_>) -> io::Result<Option<Value>> + Send + Sync + 'static,
) -> io::Result<Workspaces> {
    start_with_workspace(home, view, respond, None)
}

pub(super) struct WorkspaceFixture {
    pub workspace_id: &'static str,
    pub other_workspace_id: &'static str,
    pub respond: fn(&Target, &Value) -> Option<Value>,
}

pub(super) fn start_with_workspace(
    home: &Path,
    view: impl Fn(&Target) -> ConversationView + Send + Sync + 'static,
    respond: impl Fn(Request<'_>) -> io::Result<Option<Value>> + Send + Sync + 'static,
    fixture: Option<WorkspaceFixture>,
) -> io::Result<Workspaces> {
    let device = loopback_workspace_service(home.join("mock-service"));
    let endpoint = device.workspace_device()?;
    fs::create_dir_all(home)?;
    fs::write(home.join("service.json"), serde_json::to_vec(&endpoint)?)?;
    let workspace = fixture
        .as_ref()
        .map(|f| f.workspace_id.to_owned())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let other_workspace = fixture
        .as_ref()
        .map(|f| f.other_workspace_id.to_owned())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let connection = format!("{}/{}", endpoint.id(), workspace);
    let client = home.join("Library/Application Support/Agent/client");
    fs::create_dir_all(&client)?;
    let store = ServiceStore::load(home.join("service"))?;
    let id = if fixture.is_some() {
        "0063c090-03f7-4d54-9d54-87702f587a1a".to_owned()
    } else {
        Uuid::new_v4().to_string()
    };
    let record = store.create("fixture", &id, "Example chat")?;
    let second = store.create("fixture", &Uuid::new_v4().to_string(), "Second chat")?;
    let document_dir = store.conversation_dir(&id)?;
    let document = Conversation {
        id: id.clone(),
        entry_list: if fixture.is_some() {
            view(&Target {
                id: endpoint.id(),
                name: endpoint.name.clone(),
            })
            .entry_list
        } else {
            vec![Entry::text(
                "Agent",
                format!("{}END_MARKER", "long JSON string ".repeat(100)),
            )]
        },
        ..Default::default()
    };
    document.save(&document_dir)?;
    let selection = json!({"host":connection, "conversation":id});
    fs::write(
        client.join("selection.json"),
        serde_json::to_vec(&selection)?,
    )?;
    let names = Workspaces {
        first: format!("Workspace {}", &workspace[..8]),
        other: format!("Workspace {}", &other_workspace[..8]),
    };
    let peer_path = home.join("Library/Application Support/Agent/devices.json");
    let mut peer = endpoint.clone();
    peer.name = "Office Mac".into();
    let devices = DeviceStore {
        name: if fixture.is_some() {
            "Studio".into()
        } else {
            String::new()
        },
        name_override: fixture.as_ref().map(|_| "Studio".to_owned()),
        peer_list: vec![Peer {
            device: peer,
            may_control_us: true,
            target: false,
            name_override: None,
        }],
        ..Default::default()
    };
    fs::write(peer_path, serde_json::to_vec(&devices)?)?;
    let service = Target {
        id: endpoint.id(),
        name: endpoint.name,
    };
    *device.service_handler.lock().unwrap() = Some(std::sync::Arc::new(move |sender, request| {
        if let Some(reply) = fixture
            .as_ref()
            .and_then(|f| (f.respond)(&sender, &request))
        {
            return Ok(reply);
        }
        if request["workspace_action"] == "memberships" {
            return Ok(json!({"workspace_list":[workspace, other_workspace]}));
        }
        let other = request["workspace_id"] == other_workspace;
        if request["workspace_id"] != workspace && !other {
            return Err(io::Error::other("Wrong workspace"));
        }
        let request: ServiceRequest = serde_json::from_value(request["request"].clone())?;
        if let Some(response) = respond(Request {
            chat_id: &id,
            second: &second,
            other_workspace: other,
            operation: &request,
        })? {
            return Ok(response);
        }
        let response = match request {
            ServiceRequest::List => serde_json::to_value(ServiceListing {
                conversation_list: if other {
                    vec![second.clone()]
                } else {
                    vec![record.clone(), second.clone()]
                },
                service: service.clone(),
                default_target_list: vec![],
                target_list: vec![],
                model_settings: Default::default(),
            })?,
            ServiceRequest::ConversationJson {
                events,
                offset,
                snapshot,
                ..
            } => super::conversation_json::chunk(&document_dir, events, offset, snapshot)?,
            ServiceRequest::Get { id: requested, .. } if requested == second.id => {
                serde_json::to_value(ConversationResponse {
                    conversation: ConversationView {
                        id: second.id.clone(),
                        entry_list: vec![Entry::text("Agent", "Second chat reply")],
                        ..Default::default()
                    },
                    record: second.clone(),
                    running: false,
                    revision: 1,
                    image_by_id: Default::default(),
                    target_list: vec![],
                })?
            }
            ServiceRequest::Get { id: requested, .. } if requested == id => {
                let mut conversation = view(&sender);
                conversation.id = id.clone();
                let running = conversation.status == "Running";
                serde_json::to_value(ConversationResponse {
                    conversation,
                    record: record.clone(),
                    running,
                    revision: 1,
                    image_by_id: Default::default(),
                    target_list: vec![],
                })?
            }
            ServiceRequest::ModelOptions => json!({"model_option_list":[]}),
            ServiceRequest::Account => json!({"account":null}),
            _ => return Err(io::Error::other("Unsupported scenario request")),
        };
        Ok(response)
    }));
    Ok(names)
}
