use crate::service::default_workspace_name::default_workspace_name;
use crate::service::screen_gallery::{
    GALLERY_WORKSPACE_ID as WORKSPACE, device::Device, isolated_service,
    wait_for_check::wait_for_check, workspace_file::save_workspace,
};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{io, path::Path};

pub(in super::super) fn start(
    directory: &Path,
    endpoint: &Path,
    case: &'static str,
    device: &dyn Device,
) -> io::Result<()> {
    let empty = case == "clients_empty";
    seed_workspace(directory, empty)?;

    let runner_home = device.runner_home();
    let first_load = AtomicBool::new(true);
    isolated_service::serve(directory, endpoint, move |service, mut sender, request| {
        // Give the test app's temporary identity the Admin role in the fixture.
        sender.id = ADMIN.into();
        if request["workspace_action"] != "clients" {
            return service.handle(sender, request);
        }

        if empty {
            if first_load.swap(false, Ordering::Relaxed) {
                return Err(io::Error::other("Clients unavailable"));
            }
            return service.handle(sender, request);
        }

        let mut reply = service.handle(sender, request)?;
        let clients = &mut reply["client_by_id"];
        if case == "loading" {
            let runner = runner_home()?;
            wait_for_check(&runner, "clients")?;
            if runner.join("Documents/clients_reopening.checked").is_file() {
                wait_for_check(&runner, "clients_reopened")?;
                clients["docs"]["pairing"] = pairing("4821");
            }
        }

        // Keep the times on screen the same however long the test takes.
        clients["build"]["last_seen"] = json!(now() - 120);
        clients["tests"]["last_seen"] = json!(now() - 3_600);
        Ok(reply)
    })
}

const ADMIN: &str = "admin";

fn seed_workspace(directory: &Path, empty: bool) -> io::Result<()> {
    let mut workspace = json!({
        "name":default_workspace_name(WORKSPACE),
        "secret_key_hash":"a".repeat(64),
        "device_by_id":{ADMIN:{"name":"Studio Mac","admin":true,"tool":false}}
    });
    if !empty {
        workspace["client_by_id"] = json!({
            "build":{"name":"Build", "last_seen":now()},
            "tests":{"name":"Tests", "last_seen":now()},
            "docs":{"name":"Docs"},
            "deploy":{"name":"Deploy", "pairing":pairing("0916")}
        });
    }

    save_workspace(directory, WORKSPACE, workspace)
}

fn pairing(code: &str) -> Value {
    json!({"code":code, "expires_at":now() + 600})
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
