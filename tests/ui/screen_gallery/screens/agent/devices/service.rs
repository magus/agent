use crate::protocol::Target;
use crate::service::screen_gallery::{
    GALLERY_WORKSPACE_ID as WORKSPACE, device::Device, isolated_service,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{fs, io, path::Path, process::Output};

pub(in super::super) fn start(
    directory: &Path,
    endpoint: &Path,
    case: &'static str,
    device: &dyn Device,
) -> io::Result<()> {
    let device_name = device.name();
    let viewer = if device_name == "iPhone" {
        "phone"
    } else {
        "studio"
    };
    seed_workspace(directory, device_name, viewer, case == "last_admin")?;

    let runner_home = device.runner_home();

    let home = directory.to_owned();
    let first_load = AtomicBool::new(true);
    let first_approval = AtomicBool::new(true);
    let first_denial = AtomicBool::new(true);
    let first_admin_invite = AtomicBool::new(true);
    let first_save = AtomicBool::new(true);
    isolated_service::serve(directory, endpoint, move |service, mut sender, request| {
        // Map the test app's temporary identity to the matching member in the fixture.
        sender.id = viewer.into();
        let action = request["workspace_action"].as_str().unwrap_or_default();
        let loading = action == "access";

        let captures_loading =
            case == "loading" && matches!(action, "memberships" | "access" | "create_invite");
        if captures_loading {
            let runner = runner_home()?;
            wait_for_check(&runner, action)?;
        }

        if loading && first_load.swap(false, Ordering::Relaxed) {
            match case {
                "device_requests" => {
                    service.handle(requester("MacBook"), join())?;
                }
                "devices_empty" => return Err(io::Error::other("Devices unavailable")),
                _ => {}
            }
        }

        let approving = action == "decide_link" && request["approve"] == true;
        if approving && first_approval.swap(false, Ordering::Relaxed) {
            return Err(io::Error::other("Approval unavailable"));
        }
        let denying = action == "decide_link" && request["approve"] == false;
        if denying && first_denial.swap(false, Ordering::Relaxed) {
            return Err(io::Error::other("Denial unavailable"));
        }

        let admin_invite = action == "create_invite" && request["access"]["admin"] == true;
        if admin_invite && first_admin_invite.swap(false, Ordering::Relaxed) {
            // The old Tool invite must disappear before the new request fails.
            let runner = runner_home()?;
            wait_for_check(&runner, "change_invite")?;
            return Err(io::Error::other("Invite unavailable"));
        }

        let grant_admin = action == "update_device"
            && request["change"]["device_id"] == "test"
            && request["change"]["updated"]["access"]["admin"] == true;
        if grant_admin {
            if first_save.swap(false, Ordering::Relaxed) {
                return Err(io::Error::other("Save unavailable"));
            }
            // Another Admin saves first while this device retries its edit.
            let other = if viewer == "phone" { "studio" } else { "phone" };
            let mut rename = request.clone();
            rename["change"]["updated"] = request["change"]["previous"].clone();
            rename["change"]["updated"]["name"] = json!("Design Mac");
            service.handle(requester(other), rename)?;
        }

        let mut reply = service.handle(sender, request)?;
        if grant_admin {
            // Check the saved state before this test edits the same device again.
            check(&home, "conflict")?;

            // Reply during the first toast's 400 ms exit animation.
            if viewer == "phone" {
                std::thread::sleep(Duration::from_millis(120));
            }
        }
        if approving {
            service.handle(requester("Office Mac"), join())?;
        }
        if loading {
            if case == "loading" {
                let runner = runner_home()?;
                if runner.join("Documents/reopening.checked").is_file() {
                    wait_for_check(&runner, "reopened")?;
                    reply["access_by_device"]["new"] = json!({"admin":false,"tool":true});
                    reply["name_by_device"]["new"] = json!("New Mac");
                }
            }
            if case == "devices_empty" {
                // The empty wireframe cannot occur with an enrolled Admin.
                reply["access_by_device"] = json!({});
            }
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs();
            reply["last_contact_by_device"] = json!({
                "phone":now, "studio":now, "test":now-120, "mini":now-300, "MacBook":now
            });
        }
        Ok(reply)
    })
}

// Release each reply when XCTest finishes its checks, even on a slow VM.
fn wait_for_check(runner: &Path, name: &str) -> io::Result<()> {
    let marker = runner.join("Documents").join(format!("{name}.checked"));
    let start = Instant::now();
    while !marker.is_file() {
        if start.elapsed() >= Duration::from_secs(20) {
            return Err(io::Error::other(format!("Missing loading check: {name}")));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

fn seed_workspace(
    directory: &Path,
    device_name: &str,
    viewer: &str,
    last_admin: bool,
) -> io::Result<()> {
    let mut workspace = json!({
        "recovery_verifier":format!("{:x}", Sha256::digest("first-test-key")),
        "name_by_device":{"studio":"Studio Mac","phone":"iPhone","test":"Test Mac","mini":"Mac mini"},
        "access_by_device":{
            "phone":{"admin":true,"tool":false},
            "studio":{"admin":true,"tool":true},
            "test":{"admin":false,"tool":false},
            "mini":{"admin":false,"tool":true}
        }
    });
    if last_admin {
        workspace["access_by_device"] = json!({viewer:{"admin":true,"tool":false}});
        workspace["name_by_device"] = json!({viewer:device_name});
    }

    // Seed all four links so the actual URLs and QR codes are stable across runs.
    let mut invite_by_id = serde_json::Map::new();
    for (id, admin, tool) in [
        ("7545fdd7-c321-4d3e-aa56-e59c6404c694", false, false),
        (TOOL_INVITE, false, true),
        ("3e5446a3-34cd-4258-afca-60d391da9e89", true, false),
        ("85b16af2-71bf-4600-b191-7c7de92a4437", true, true),
    ] {
        let access = json!({"admin":admin, "tool":tool});
        invite_by_id.insert(id.into(), json!({"workspace_id":WORKSPACE,"access":access}));
    }

    let stored = json!({
        "workspace_by_id":{WORKSPACE:workspace},
        "invite_by_id":invite_by_id
    });
    let data = serde_json::to_vec(&stored)?;
    fs::write(directory.join("workspaces.json"), data)
}

fn requester(name: &str) -> Target {
    Target {
        id: name.into(),
        name: name.into(),
    }
}

const TOOL_INVITE: &str = "8998f0e3-6188-4279-91ba-3f684012c731";

fn join() -> Value {
    json!({"workspace_action":"begin_link","invite_id":TOOL_INVITE})
}

pub(in super::super) fn check_invite(directory: &Path, clipboard: Output) -> io::Result<()> {
    let data = fs::read(directory.join("workspaces.json"))?;
    let registry: Value = serde_json::from_slice(&data)?;
    let text = std::str::from_utf8(&clipboard.stdout).map_err(io::Error::other)?;
    let id = text
        .trim_end()
        .strip_prefix("agent://workspace/invite/")
        .unwrap_or_default();
    let invite = &registry["invite_by_id"][id];
    let offered = json!({"admin":true,"tool":false});
    if !clipboard.status.success()
        || invite["workspace_id"] != WORKSPACE
        || invite["access"] != offered
    {
        return Err(io::Error::other("Expected the copied Admin-only invite"));
    }
    Ok(())
}

pub(in super::super) fn check(directory: &Path, case: &str) -> io::Result<()> {
    let data = fs::read(directory.join("workspaces.json"))?;
    let registry: Value = serde_json::from_slice(&data)?;
    let workspace = &registry["workspace_by_id"][WORKSPACE];
    let access = &workspace["access_by_device"];
    let none = json!({"admin":false,"tool":false});
    let valid = match case {
        "devices" => {
            workspace["name_by_device"]["test"] == "Office Mac"
                && access["test"] == none
                && access["studio"]["admin"] == true
                && access["studio"]["tool"] == true
        }
        "device_requests" => access["MacBook"]["tool"] == true && access["Office Mac"].is_null(),
        "conflict" => workspace["name_by_device"]["test"] == "Design Mac" && access["test"] == none,
        "last_admin" => access
            .as_object()
            .is_some_and(|map| map.len() == 1 && map.values().all(|grant| grant == &none)),
        "devices_empty" => true,
        _ => unreachable!(),
    };
    if !valid {
        return Err(io::Error::other(format!(
            "Unexpected saved device changes for {case}"
        )));
    }
    Ok(())
}
