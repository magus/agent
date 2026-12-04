use super::mock_workspace_service::WorkspaceFixture;
use crate::protocol::Target;
use serde_json::{Value, json};

pub(super) const FIRST: &str = "ef175a56-5408-4566-869f-fed8342ce422";
pub(super) const OTHER: &str = "ba96300a-6f3b-4830-a965-4524954d07d9";
pub(super) const PENDING: &str = "a9f8044d-10eb-408e-b34f-ebddc482ff01";
pub(super) const APPROVED: &str = "a9f8044d-10eb-408e-b34f-ebddc482ff03";
pub(super) const DENIED: &str = "a9f8044d-10eb-408e-b34f-ebddc482ff02";

pub(super) fn fixture(respond: fn(&Target, &Value) -> Option<Value>) -> WorkspaceFixture {
    WorkspaceFixture {
        workspace_id: FIRST,
        other_workspace_id: OTHER,
        respond,
    }
}

pub(super) fn reply(_: &Target, request: &Value) -> Option<Value> {
    let workspace = request["workspace_id"].as_str().unwrap_or_default();
    match request["workspace_action"].as_str()? {
        "request" if request["request"]["action"] == "model_options" => {
            let options = if workspace == OTHER {
                vec![crate::protocol::ModelOption {
                    model: "gpt-5".into(),
                    reasoning_effort_list: vec!["low".into(), "medium".into(), "high".into()],
                }]
            } else {
                vec![]
            };
            Some(json!({"model_option_list":options}))
        }
        "request" if workspace == APPROVED && request["request"]["action"] == "list" => {
            Some(json!(crate::protocol::ServiceListing {
                conversation_list: vec![],
                target_list: vec![],
                default_target_list: vec![],
                model_settings: Default::default(),
                service: Target {
                    id: "gallery".into(),
                    name: "Gallery".into()
                },
            }))
        }
        "request_status" if workspace == APPROVED => {
            Some(json!({"status":"approved","access":{"admin":true,"tool":false}}))
        }
        "request" if workspace == OTHER && request["request"]["action"] == "account" => {
            Some(json!({"account":"studio@example.test"}))
        }
        "pending_links" if workspace == FIRST => Some(json!({"request_by_id":{
            "request":{"device":{"id":"new-mac","name":"Studio Mac"},"access":{"admin":true,"tool":true},
            "expires_at": 1700000000}
        }})),
        "pending_links" => Some(json!({"request_by_id":{}})),
        "link_status" if workspace == FIRST => Some(json!({"access":{"admin":true,"tool":false}})),
        "link_status" => Some(json!({"access":null})),
        "request_status" if workspace == DENIED => Some(json!({"status":"denied"})),
        "request_status" | "begin_link" => {
            Some(json!({"status":"pending","request_id":"request","expires_at":1700000000}))
        }
        "rotate" | "create" | "cancel_link" => Some(json!({})),
        _ => None,
    }
}

pub(super) fn fresh(sender: &Target, request: &Value) -> Option<Value> {
    if request["workspace_action"] == "memberships" {
        return Some(json!({"workspace_list":[]}));
    }
    reply(sender, request)
}
