use crate::protocol::Target;
use crate::service::screen_gallery::{GALLERY_WORKSPACE_ID, isolated_service};
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fs, io, path::Path};

#[derive(Clone, Copy)]
pub(in super::super) enum MemberAccess {
    Tool,
    NoRoles,
}

impl MemberAccess {
    pub(in super::super) fn gallery_state(self) -> &'static str {
        match self {
            Self::Tool => "workspace_role_tool",
            Self::NoRoles => "workspace_role_none",
        }
    }
}

pub(in super::super) fn start(
    directory: &Path,
    endpoint: &Path,
    access: MemberAccess,
    device_name: &'static str,
) -> io::Result<()> {
    let home = directory.join(access.gallery_state());
    fs::create_dir(&home)?;

    let workspace = GALLERY_WORKSPACE_ID;
    let invite = uuid::Uuid::new_v4().to_string();
    let tool = matches!(access, MemberAccess::Tool);
    let stored = json!({
        "workspace_by_id": { workspace: {
            "recovery_verifier":"a".repeat(64),
            "access_by_device":{"owner":{"admin":true,"tool":false}}
        }},
        "invite_by_id": { &invite: {"workspace_id":workspace,"access":{"admin":false,"tool":tool}} }
    });
    fs::write(home.join("workspaces.json"), serde_json::to_vec(&stored)?)?;

    // The Mac gallery uses a fresh device identity per launch. Enroll the actual caller.
    isolated_service::serve(&home, endpoint, move |service, mut sender, request| {
        if request["workspace_action"] == "memberships" {
            sender.name = device_name.into();
            let pending = service.handle(
                sender.clone(),
                json!({"workspace_action":"begin_link","invite_id":invite}),
            )?;
            if let Some(id) = pending["request_id"].as_str() {
                let owner = Target {
                    id: "owner".into(),
                    name: "Owner".into(),
                };
                service.handle(owner, json!({"workspace_action":"decide_link","workspace_id":workspace,"request_id":id,"approve":true}))?;
            }
        }
        service.handle(sender, request)
    })
}

/// Answer the first membership check. Hold each later one past the app's next poll, then fail it.
pub(in super::super) fn start_outage(directory: &Path, endpoint: &Path) -> io::Result<()> {
    let home = directory.join("service_outage");
    fs::create_dir(&home)?;

    let answered = AtomicBool::new(false);
    isolated_service::serve(&home, endpoint, move |service, sender, request| {
        if request["workspace_action"] != "memberships" {
            return service.handle(sender, request);
        }
        if answered.swap(true, Ordering::Relaxed) {
            std::thread::sleep(Duration::from_secs(6));
            return Err(io::Error::other("Service unavailable"));
        }

        // A pending request makes the app check every five seconds.
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        Ok(json!({
            "workspace_list":[GALLERY_WORKSPACE_ID],
            "migrated_workspace_id":null,
            "memberships":[{
                "id":GALLERY_WORKSPACE_ID, "name":"Studio", "device_name":"iPhone",
                "admin":false, "tool":false
            }],
            "pending_requests":[{
                "id":"pending", "workspace_id":"other", "name":"Office", "expires_at":now + 600
            }]
        }))
    })
}
