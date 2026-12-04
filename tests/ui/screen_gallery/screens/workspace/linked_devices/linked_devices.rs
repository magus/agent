use super::mac_capture;
use crate::protocol::Target;
use serde_json::{Value, json};
use std::io;

use super::workspace::fixture;

fn access(sender: &Target, request: &Value, mixed: bool) -> Option<Value> {
    match request["workspace_action"].as_str()? {
        "pending_links" => Some(json!({"request_by_id":{}})),
        "access" => {
            let mut grants = json!({sender.id.clone(): {"admin":true,"tool":mixed}});
            let mut names = json!({});
            if mixed {
                grants["000-iphone"] = json!({"admin":true,"tool":false});
                names["000-iphone"] = json!("iPhone");
                grants["001-mini"] = json!({"admin":false,"tool":true});
                names["001-mini"] = json!("Mac mini");
            }
            Some(json!({"access_by_device":grants,"name_by_device":names}))
        }
        _ => None,
    }
}

#[test]
fn device_access() -> io::Result<()> {
    mac_capture(
        "workspace/linked_devices",
        "device_access",
        fixture(|s, r| access(s, r, true)),
        &[
            "menu",
            "Workspace…",
            "press",
            "Linked devices",
            "visible",
            "Mac mini",
        ],
    )
}

#[test]
fn last_admin() -> io::Result<()> {
    mac_capture(
        "workspace/linked_devices",
        "last_admin",
        fixture(|s, r| access(s, r, false)),
        &[
            "menu",
            "Workspace…",
            "press",
            "Linked devices",
            "visible",
            "Access",
        ],
    )
}

#[test]
fn remove_last_admin() -> io::Result<()> {
    mac_capture(
        "workspace/linked_devices",
        "remove_last_admin",
        fixture(|s, r| access(s, r, false)),
        &[
            "menu",
            "Workspace…",
            "press",
            "Linked devices",
            "press",
            "Remove Admin access…",
            "visible",
            "Remove access",
        ],
    )
}
