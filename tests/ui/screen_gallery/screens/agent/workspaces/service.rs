use crate::service::screen_gallery::isolated_service;
use serde_json::json;
use std::sync::Mutex;
use std::{fs, io, path::Path};

pub(in super::super) fn start(directory: &Path, endpoint: &Path) -> io::Result<()> {
    let home = directory.join("workspaces");
    fs::create_dir(&home)?;

    let mut workspace_by_id = serde_json::Map::new();
    let mut invite_by_id = serde_json::Map::new();
    for (index, name) in ["Amber Grove", "Quiet Lake"].iter().enumerate() {
        let id = format!("00000000-0000-4000-8000-{index:012}");
        let invite = uuid::Uuid::new_v4().to_string();
        workspace_by_id.insert(
            id.clone(),
            json!({
                "name":name,
                "recovery_verifier":format!("{index:064x}"),
                "access_by_device":{"owner":{"admin":true,"tool":false}}
            }),
        );
        invite_by_id.insert(
            invite,
            json!({
                "workspace_id":id,
                "access":{"admin":true,"tool":false}
            }),
        );
    }
    let stored = json!({"workspace_by_id":workspace_by_id,"invite_by_id":invite_by_id});
    fs::write(home.join("workspaces.json"), serde_json::to_vec(&stored)?)?;

    // Return pending requests once. Approve them when the app refreshes the list.
    let approvals = Mutex::new(None);
    isolated_service::serve(&home, endpoint, move |service, sender, request| {
        if request["workspace_action"] != "memberships" {
            return service.handle(sender, request);
        }

        let mut approvals = approvals.lock().unwrap();
        if let Some(decision_list) = approvals.as_mut() {
            let owner = crate::protocol::Target {
                id: "owner".into(),
                name: "Owner".into(),
            };
            for decision in std::mem::take(decision_list) {
                service.handle(owner.clone(), decision)?;
            }
        } else {
            let mut decision_list = Vec::new();
            for (invite, grant) in &invite_by_id {
                let begin = json!({"workspace_action":"begin_link","invite_id":invite});
                let pending = service.handle(sender.clone(), begin)?;
                decision_list.push(json!({
                    "workspace_action":"decide_link",
                    "workspace_id":grant["workspace_id"],
                    "request_id":pending["request_id"],
                    "approve":true
                }));
            }
            *approvals = Some(decision_list);
        }

        service.handle(sender, request)
    })
}
