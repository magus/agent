use super::*;
use crate::core::temp_dir::TempDir;
use crate::devices::device_with_kind;
use security_framework::passwords;
use std::fs;

#[test]
fn a_workspace_and_its_tools_are_restored_from_one_file() {
    let directory = TempDir::new().unwrap();
    let id = uuid::Uuid::new_v4().to_string();
    let key = "disposable-test-secret";
    let host = DeviceService::test_service("Test service");
    let service = Arc::new(WorkspaceService::load(&directory.0, host.clone()).unwrap());
    let handler = service.clone();
    *host.service_handler.lock().unwrap() = Some(Arc::new(move |sender, request| {
        handler.handle(sender, request)
    }));
    let endpoint = host.workspace_device().unwrap();
    let mac = device_with_kind("Studio Mac", true);
    let call = |request| mac.configured_workspace_call(&endpoint, request).unwrap();

    let key_hash = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(key));
    call(json!({"workspace_action":"create","workspace_id":id,"recovery_verifier":key_hash}));
    call(json!({
        "workspace_action":"link_with_key", "secret_key":key, "access":{"admin":true,"tool":true}
    }));
    let device = mac.local_target();
    assert_eq!(
        call(json!({"workspace_action":"tool_access"})),
        json!({"allowed":true})
    );

    // The whole workspace is one file. The service adds nothing beside it.
    assert_eq!(list(&directory.0), ["workspaces"]);
    assert_eq!(list(&directory.0.join("workspaces")), [id.as_str()]);
    let folder = directory.0.join("workspaces").join(&id);
    assert_eq!(list(&folder), ["workspace.json"]);
    assert_eq!(
        service.tool_call_folders().unwrap(),
        [folder.join("tool_calls")]
    );
    let saved: Value =
        serde_json::from_slice(&fs::read(folder.join("workspace.json")).unwrap()).unwrap();
    assert_eq!(saved["secret_key_hash"], key_hash);
    assert_eq!(
        saved["device_by_id"][&device.id],
        json!({"name":"Studio Mac", "admin":true, "tool":true})
    );

    let restarted_host = DeviceService::test_service("Test service");
    let restarted = WorkspaceService::load(&directory.0, restarted_host).unwrap();
    let targets = restarted.tools_for(&id).device_list();
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].id, device.id);
    assert_eq!(targets[0].name, "Studio Mac");
}

#[test]
fn deleting_a_folder_deletes_the_workspace_while_the_service_runs() {
    let directory = TempDir::new().unwrap();
    let host = DeviceService::test_service("Test service");
    let service = WorkspaceService::load(&directory.0, host).unwrap();
    let admin = Target {
        id: "admin".into(),
        name: "Mac".into(),
    };
    let [deleted, kept] = [0, 1].map(|index| {
        let id = uuid::Uuid::new_v4().to_string();
        let create = json!({
            "workspace_action":"create", "workspace_id":id,
            "recovery_verifier":format!("{index:064x}")
        });
        service.handle(admin.clone(), create).unwrap();
        id
    });
    // Use disposable Keychain entries for the ChatGPT logins.
    let login = |id: &str| format!("com.iamnoah.agent.workspace.{id}.chatgpt");
    let has_login = |id: &str| passwords::get_generic_password(&login(id), "account").is_ok();
    let leftover = uuid::Uuid::new_v4().to_string();
    for id in [&deleted, &kept, &leftover] {
        passwords::set_generic_password(&login(id), "account", b"fixture").unwrap();
    }

    fs::remove_dir_all(service.files.folder(&deleted)).unwrap();
    let rename = json!({"workspace_action":"rename","workspace_id":deleted,"name":"Studio"});
    assert!(service.handle(admin.clone(), rename).is_err());
    let list_mine = json!({"workspace_action":"memberships"});
    let mine = service.handle(admin.clone(), list_mine.clone()).unwrap();
    assert_eq!(mine["workspace_list"], json!([kept]));
    assert!(!service.files.folder(&deleted).exists());
    assert!(!has_login(&deleted));

    service
        .remove_leftover_logins(vec![kept.clone(), leftover.clone()])
        .unwrap();
    let logins = (has_login(&kept), has_login(&leftover));
    remove_login(&kept).unwrap();
    assert_eq!(logins, (true, false));

    // Deleting everything leaves a service that can start again from nothing.
    fs::remove_dir_all(&directory.0).unwrap();
    let mine = service.handle(admin.clone(), list_mine).unwrap();
    assert_eq!(mine["memberships"], json!([]));
    let create = json!({
        "workspace_action":"create", "workspace_id":deleted, "recovery_verifier":"b".repeat(64)
    });
    service.handle(admin, create).unwrap();
    assert!(service.files.exists(&deleted).unwrap());
}

fn list(directory: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}
