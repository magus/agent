use super::WorkspaceService;
use crate::devices::device_with_kind;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::sync::Arc;
use uuid::Uuid;

#[test]
fn enrolled_devices_retain_only_their_workspace_access_after_reload() {
    let directory = std::env::temp_dir().join(Uuid::new_v4().to_string());
    fs::create_dir(&directory).unwrap();
    let server = device_with_kind("shared service", false);
    let host = server.workspace_device().unwrap();
    let load = || {
        let service = Arc::new(WorkspaceService::load(directory.clone(), server.clone()).unwrap());
        let handler = service.clone();
        *server.service_handler.lock().unwrap() = Some(Arc::new(move |sender, request| {
            handler.handle(sender, request)
        }));
        service
    };
    let mut current_service = load();

    let alice = device_with_kind("owner Mac", true);
    let bob = device_with_kind("another owner", true);
    let replacement = device_with_kind("replacement", true);
    let first = Uuid::new_v4().to_string();
    let second = Uuid::new_v4().to_string();
    let first_key = Uuid::new_v4().to_string();
    let second_key = Uuid::new_v4().to_string();
    for (device, workspace, recovery) in
        [(&alice, &first, &first_key), (&bob, &second, &second_key)]
    {
        let verifier = format!("{:x}", Sha256::digest(recovery.as_bytes()));
        device
            .configured_workspace_call(
                &host,
                json!({
                    "workspace_action":"create", "workspace_id":workspace,
                    "recovery_verifier":verifier
                }),
            )
            .unwrap();
    }

    let route = |workspace: &str, request: Value| json!({"workspace_action":"request","workspace_id":workspace,"request":request});
    let chat = Uuid::new_v4().to_string();
    alice
        .configured_workspace_call(
            &host,
            route(
                &first,
                json!({
                    "action":"create","id":chat,"title":"Migration isolation check"
                }),
            ),
        )
        .unwrap();

    let chat_directory = directory
        .join("workspaces")
        .join(&first)
        .join("conversations")
        .join(&chat);
    let image_name = format!("{}.jpg", Uuid::new_v4());
    let image = chat_directory.join(&image_name);
    fs::write(&image, b"saved attachment").unwrap();
    let transcript = json!({
        "id":chat,"model":"test","input_list":[],"status":"Done",
        "entry_list":[{"role":"Tool","text":"Saved attachment","image":image}]
    });
    fs::write(
        chat_directory.join("conversation.json"),
        serde_json::to_vec(&transcript).unwrap(),
    )
    .unwrap();
    // Use disposable Keychain entries. Sign-out on the second workspace has no token to revoke.
    let first_provider = format!("com.iamnoah.agent.workspace.{first}.chatgpt");
    let second_provider = format!("com.iamnoah.agent.workspace.{second}.chatgpt");
    let first_account = json!({"client_id":"owner-registration","subject":"first-owner",
        "label":"First test owner","tokens":{"access_token":"fixture","refresh_token":"fixture",
        "expires_at":0,"scope":""}});
    let second_account = json!({"client_id":"second-registration","subject":"second-owner",
        "label":"Second test owner","tokens":null});
    for (keychain_service, account) in [
        (&first_provider, first_account),
        (&second_provider, second_account),
    ] {
        security_framework::passwords::set_generic_password(
            keychain_service,
            "account",
            &serde_json::to_vec(&account).unwrap(),
        )
        .unwrap();
    }
    let target = device_with_kind("tool-only Mac", true);
    let target_id = target.local_target().id;
    let tool_only = json!({"admin":false,"tool":true});
    let begin_invite = |access: &Value| {
        let create =
            json!({"workspace_action":"create_invite","workspace_id":first,"access":access});
        let invite = alice.configured_workspace_call(&host, create).unwrap();
        json!({"workspace_action":"begin_link","invite_id":invite["invite_id"]})
    };

    let pending = target
        .configured_workspace_call(&host, begin_invite(&tool_only))
        .unwrap();
    alice
        .configured_workspace_call(
            &host,
            json!({
                "workspace_action":"decide_link","workspace_id":first,
                "request_id":pending["request_id"],"approve":true
            }),
        )
        .unwrap();
    target.configured_workspace_call(&host, json!({
        "workspace_action":"activate_tool","workspace_id":first,"device":target.workspace_device().unwrap()
    })).unwrap();
    target.trust_workspace_controller(host.clone()).unwrap();

    for after_reload in [false, true] {
        if after_reload {
            current_service = load();
        }
        let list = json!({"action":"list"});
        let own = bob
            .configured_workspace_call(&host, route(&second, list.clone()))
            .unwrap();
        assert_eq!(own["conversation_list"], json!([]));
        assert_eq!(own["target_list"], json!([]));
        for request in [
            list,
            json!({"action":"account"}),
            json!({"action":"sign_out"}),
            json!({"action":"get","id":chat}),
            json!({"action":"retrieve","id":chat}),
            json!({"action":"stop","id":chat}),
        ] {
            assert!(
                bob.configured_workspace_call(&host, route(&first, request))
                    .is_err()
            );
        }
        for request in [
            json!({"action":"get","id":chat}),
            json!({"action":"conversation_json","id":chat,"events":false,"offset":0}),
            json!({"action":"retrieve","id":chat}),
            json!({"action":"set_targets","id":chat,"target_list":[]}),
        ] {
            assert!(
                bob.configured_workspace_call(&host, route(&second, request))
                    .is_err()
            );
        }

        let alice_list = alice
            .configured_workspace_call(&host, route(&first, json!({"action":"list"})))
            .unwrap();
        assert_eq!(alice_list["target_list"][0]["id"], target_id);
        assert!(
            target
                .configured_workspace_call(&host, route(&first, json!({"action":"list"})))
                .is_err()
        );
        assert!(
            bob.configured_workspace_call(
                &host,
                route(
                    &second,
                    json!({
                        "action":"set_defaults","target_list":[target_id]
                    })
                )
            )
            .is_err()
        );

        let account = json!({"action":"account"});
        let second_session = bob
            .configured_workspace_call(&host, route(&second, account.clone()))
            .unwrap();
        assert!(second_session["account"].is_null());
        let options = bob
            .configured_workspace_call(&host, route(&second, json!({"action":"model_options"})))
            .unwrap();
        assert_eq!(options["model_option_list"], json!([]));
        bob.configured_workspace_call(&host, route(&second, json!({"action":"sign_out"})))
            .unwrap();
        let first_session = alice
            .configured_workspace_call(&host, route(&first, account))
            .unwrap();
        assert_eq!(first_session["account"], "First test owner");

        let grants = json!({"admin":true,"tool":false});
        let pending = replacement
            .configured_workspace_call(&host, begin_invite(&grants))
            .unwrap();
        let approve = json!({"workspace_action":"decide_link","workspace_id":first,
            "request_id":pending["request_id"],"approve":true});
        assert!(bob.configured_workspace_call(&host, approve).is_err());
        assert!(
            replacement
                .configured_workspace_call(&host, route(&first, json!({"action":"list"})))
                .is_err()
        );
        let original = alice
            .configured_workspace_call(&host, route(&first, json!({"action":"get","id":chat})))
            .unwrap();
        assert_eq!(original["record"]["id"], chat);
        assert_eq!(
            original["image_by_id"][&image_name],
            "c2F2ZWQgYXR0YWNobWVudA=="
        );
    }
    // One Mac has Admin and Tool in the first workspace and only Tool in the second.
    for (key, admin) in [(&first_key, true), (&second_key, false)] {
        target
            .configured_workspace_call(
                &host,
                json!({
                    "workspace_action": "link_with_key", "secret_key": key,
                    "access": {"admin": admin, "tool": true}
                }),
            )
            .unwrap();
    }
    let tools = current_service.tools_for(&first, directory.join("test-transfers"));
    let request_id = Uuid::new_v4().to_string();
    let queued_tool = json!({"tool":"shell","command":"hostname","cwd":"/","timeout_seconds":5});
    let device = target.workspace_device().unwrap();
    let disconnected = server.disconnect_test_target(&target_id);
    assert!(tools.info(&target_id).is_err());
    let revoke_tool = json!({"workspace_action":"remove_access","workspace_id":first,
        "device_id":target_id,"access":{"admin":false,"tool":true}});
    alice.configured_workspace_call(&host, revoke_tool).unwrap();
    assert_ne!(device.address, disconnected);
    server.register_workspace_target(device).unwrap();
    let error = tools
        .submit(&target_id, &request_id, queued_tool)
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    let control = crate::devices::ToolConnection::new(server.clone());
    assert!(control.info(&target_id).is_ok());
    assert!(control.status(&target_id, &request_id).is_err());
    let reloaded = load();
    let second_tools = reloaded.tools_for(&second, directory.join("second-transfers"));
    let job_id = Uuid::new_v4().to_string();
    // This checks access after reload. Allow a login shell to start under full-suite load.
    let shell_timeout = std::time::Duration::from_secs(30);
    let probe = json!({
        "tool": "shell", "command": "printf ready", "cwd": "/",
        "timeout_seconds": shell_timeout.as_secs()
    });
    second_tools.submit(&target_id, &job_id, probe).unwrap();
    let deadline = std::time::Instant::now() + shell_timeout + std::time::Duration::from_secs(5);
    loop {
        let job = second_tools.status(&target_id, &job_id).unwrap();
        if job["status"] != "running" {
            assert_eq!(job["status"], "completed", "{job}");
            assert_eq!(job["result"]["stdout"], "ready", "{job}");
            break;
        }
        assert!(std::time::Instant::now() < deadline, "{job}");
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    assert!(
        reloaded
            .tools_for(&first, directory.join("first-transfers"))
            .info(&target_id)
            .is_err()
    );
    let status = |id: &str| {
        target
            .configured_workspace_call(
                &host,
                json!({
                    "workspace_action": "link_status", "workspace_id": id
                }),
            )
            .unwrap()["access"]
            .clone()
    };
    assert_eq!(status(&first), json!({"admin":true,"tool":false}));
    assert_eq!(status(&second), tool_only);

    let mac_client = crate::client::chat::ChatClient::load(
        crate::devices::ToolConnection::new(target.clone()),
        host.clone(),
        directory.join("multi-workspace-mac"),
    )
    .unwrap();
    target.register_workspace_target(host.clone()).unwrap();
    server
        .trust_workspace_controller(target.workspace_device().unwrap())
        .unwrap();
    mac_client
        .connect(format!("{}/{}", host.id(), first))
        .unwrap();
    assert_eq!(mac_client.conversation_list().len(), 1);
    assert!(
        mac_client
            .connect(format!("{}/{}", host.id(), second))
            .is_err()
    );
    assert!(
        target
            .configured_workspace_call(&host, route(&second, json!({"action":"list"})))
            .is_err()
    );
    let recover = |key: &str| json!({"workspace_action":"link_with_key","secret_key":key,"access":{"admin":true,"tool":false}});
    replacement
        .configured_workspace_call(&host, recover(&first_key))
        .unwrap();
    let new_key = Uuid::new_v4().to_string();
    let verifier = format!("{:x}", Sha256::digest(new_key.as_bytes()));
    replacement
        .configured_workspace_call(
            &host,
            json!({
                "workspace_action":"replace_secret_key","workspace_id":first,"recovery_verifier":verifier
            }),
        )
        .unwrap();
    load();
    let new_phone = device_with_kind("clean installation", false);
    assert!(
        new_phone
            .configured_workspace_call(&host, recover(&first_key))
            .is_err()
    );
    new_phone
        .configured_workspace_call(&host, recover(&new_key))
        .unwrap();

    let remove = json!({"workspace_action":"remove_access","workspace_id":first,
        "device_id":replacement.local_target().id,"access":{"admin":true,"tool":false}});
    new_phone.configured_workspace_call(&host, remove).unwrap();
    let read = route(&first, json!({"action":"get","id":chat}));
    assert!(
        replacement
            .configured_workspace_call(&host, read.clone())
            .is_err()
    );
    assert!(alice.configured_workspace_call(&host, read).is_ok());
    // Use the native client's normal saved selection and outbox while the host is unavailable.
    new_phone.register_workspace_target(host.clone()).unwrap();
    server
        .trust_workspace_controller(new_phone.workspace_device().unwrap())
        .unwrap();
    let client_directory = directory.join("phone-client");
    let client = crate::client::chat::ChatClient::load(
        crate::devices::ToolConnection::new(new_phone.clone()),
        host.clone(),
        client_directory.clone(),
    )
    .unwrap();
    let connection = format!("{}/{}", host.id(), first);
    client.connect(connection.clone()).unwrap();
    assert_eq!(client.conversation_list().len(), 1);
    let cache = client_directory.join("workspaces").join(&connection);
    fs::create_dir_all(&cache).unwrap();
    fs::write(cache.join("offline-draft"), b"disposable cached content").unwrap();
    *server.service_handler.lock().unwrap() = None;
    let offline = client.leave_workspace(&connection, None, false).unwrap();
    assert_eq!(offline["offline"], true);
    assert!(cache.exists());
    let result = client.leave_workspace(&connection, None, true).unwrap();
    assert_eq!(result["confirmed"], false);
    assert!(client.service_host().is_err());
    assert!(!cache.exists());
    assert_eq!(
        client.pending_departures().unwrap(),
        std::slice::from_ref(&connection)
    );
    load();
    let result = client.leave_workspace(&connection, None, false).unwrap();
    assert_eq!(result["confirmed"], true);
    assert!(client.pending_departures().unwrap().is_empty());
    assert!(
        new_phone
            .configured_workspace_call(&host, route(&first, json!({"action":"list"})))
            .is_err()
    );
    drop(client);
    *server.service_handler.lock().unwrap() = None;
    let restored_directory = std::env::temp_dir().join(Uuid::new_v4().to_string());
    let copied = std::process::Command::new("/bin/cp")
        .arg("-R")
        .arg(&directory)
        .arg(&restored_directory)
        .status()
        .unwrap();
    assert!(copied.success());
    fs::remove_file(&image).unwrap();
    let restored_host = crate::devices::replacement_service(&server);
    let restored_address = restored_host.workspace_device().unwrap();
    assert_eq!(host.id(), restored_address.id());
    assert_ne!(host.address, restored_address.address);
    let restored =
        WorkspaceService::load(restored_directory.clone(), restored_host.clone()).unwrap();
    *restored_host.service_handler.lock().unwrap() = Some(Arc::new(move |sender, request| {
        restored.handle(sender, request)
    }));
    let request = route(&first, json!({"action":"get","id":chat}));
    assert!(
        alice
            .configured_workspace_call(&restored_address, request.clone())
            .is_ok()
    );
    assert!(
        bob.configured_workspace_call(&restored_address, request.clone())
            .is_err()
    );
    assert!(
        new_phone
            .configured_workspace_call(&restored_address, request)
            .is_err()
    );
    *restored_host.service_handler.lock().unwrap() = None;
    fs::remove_dir_all(restored_directory).unwrap();
    for keychain_service in [&first_provider, &second_provider] {
        security_framework::passwords::delete_generic_password(keychain_service, "account")
            .unwrap();
    }
    fs::remove_dir_all(directory).unwrap();
}
