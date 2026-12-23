use super::super::workspace_service::WorkspaceService;
use crate::core::temp_dir::TempDir;
use crate::devices::DeviceService;
use crate::protocol::Target;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::thread;

#[test]
fn changes_require_an_admin_and_match_the_reviewed_device() {
    let fixture = Fixture::new();
    let service = &fixture.service;
    let owner = device("owner");
    let phone = device("phone");
    let invite = fixture.call(
        &owner,
        json!({
            "workspace_action": "create_invite",
            "access": {"admin": false, "tool": false}
        }),
    );
    let request = service
        .handle(
            phone.clone(),
            json!({
                "workspace_action":"begin_link", "invite_id":invite["invite_id"]
            }),
        )
        .unwrap();
    let id = request["request_id"].as_str().unwrap();
    let list = fixture.devices();
    assert_eq!(list["viewer_id"], owner.id);
    assert_eq!(
        list["request_by_id"][id],
        json!({
            "device":phone, "access":{"admin":false,"tool":false}, "expires_at":request["expires_at"]
        })
    );

    fixture.call(
        &owner,
        json!({
            "workspace_action":"decide_link", "request_id":id, "approve":true
        }),
    );
    let before = details("Mac 2", false, false);
    let after = details("  Desk  ", true, true);
    let update = fixture.update(&phone, &before, &after);
    assert!(service.handle(phone.clone(), update.clone()).is_err());
    let list = json!({"workspace_action":"access","workspace_id":fixture.workspace_id});
    assert!(service.handle(phone.clone(), list).is_err());

    let read = json!({"workspace_action":"memberships"});
    service.handle(phone.clone(), read).unwrap();
    let list = fixture.devices();
    assert_eq!(list["request_by_id"], json!({}));
    assert_eq!(list["name_by_device"]["phone"], "Mac 2");
    assert!(list["last_contact_by_device"]["phone"].is_number());

    for invalid in [" ".to_owned(), "A\nB".to_owned(), "💻".repeat(65)] {
        let invalid = fixture.update(&phone, &before, &details(&invalid, true, true));
        assert!(service.handle(owner.clone(), invalid).is_err());
    }
    let taken = fixture.update(&phone, &before, &details(" MAC ", true, false));
    assert_eq!(
        service.handle(owner.clone(), taken).unwrap()["status"],
        "name_taken"
    );
    assert_eq!(
        fixture.devices()["access_by_device"]["phone"],
        before["access"]
    );
    assert_eq!(
        service.handle(owner.clone(), update.clone()).unwrap()["status"],
        "saved"
    );
    assert_eq!(
        service.handle(owner.clone(), update).unwrap()["status"],
        "changed"
    );

    let current = details("Desk", true, true);
    let remove = fixture.update(&phone, &current, &details("Desk", false, false));
    assert_eq!(service.handle(owner, remove).unwrap()["status"], "saved");
    let service = fixture.reload();
    let memberships = service
        .handle(phone.clone(), json!({"workspace_action":"memberships"}))
        .unwrap();
    let member = &memberships["memberships"][0];
    assert_eq!(member["device_name"], "Desk");
    assert_eq!(member["admin"], false);
    assert_eq!(member["tool"], false);
    service.handle(phone.clone(), recover()).unwrap();
    let memberships = service
        .handle(phone, json!({"workspace_action":"memberships"}))
        .unwrap();
    assert_eq!(memberships["memberships"][0]["device_name"], "Desk");
    assert_eq!(memberships["memberships"][0]["admin"], true);
}

#[test]
fn last_admin_check_and_rename_are_atomic() {
    let fixture = Fixture::new();
    let owner = device("owner");
    let before = details("Mac", true, false);
    let after = details("Home", false, false);
    let mut update = fixture.update(&owner, &before, &after);
    let send = |request| fixture.service.handle(owner.clone(), request).unwrap();
    assert_eq!(send(update.clone())["status"], "changed");
    update["change"]["recovery_key"] = json!("incorrect");
    assert_eq!(send(update.clone())["status"], "key_mismatch");
    assert_eq!(fixture.devices()["name_by_device"]["owner"], "Mac");
    update["change"]["recovery_key"] = json!(KEY);
    assert_eq!(send(update)["status"], "saved");
    let memberships = send(json!({"workspace_action":"memberships"}));
    assert_eq!(memberships["memberships"][0]["device_name"], "Home");
    assert_eq!(memberships["memberships"][0]["admin"], false);
    assert_eq!(memberships["workspace_list"], json!([]));
}

#[test]
fn concurrent_enrollments_and_renames_cannot_duplicate_a_name() {
    let fixture = Fixture::new();
    let service = &fixture.service;
    let ids = ["one", "two"];
    thread::scope(|scope| {
        for id in ids {
            scope.spawn(move || service.handle(device(id), recover()).unwrap());
        }
    });
    let names = &fixture.devices()["name_by_device"];
    assert_ne!(names["one"], names["two"]);
    let results = thread::scope(|scope| {
        let edits = ids.map(|id| {
            let before = details(names[id].as_str().unwrap(), true, false);
            let after = details("Office", true, false);
            let request = fixture.update(&device(id), &before, &after);
            scope.spawn(move || service.handle(device("owner"), request).unwrap())
        });
        edits.map(|edit| edit.join().unwrap())
    });
    assert_eq!(
        results
            .iter()
            .filter(|reply| reply["status"] == "saved")
            .count(),
        1
    );
    assert_eq!(
        results
            .iter()
            .filter(|reply| reply["status"] == "name_taken")
            .count(),
        1
    );
}

const KEY: &str = "disposable-test-secret";

fn device(id: &str) -> Target {
    Target {
        id: id.into(),
        name: "Mac".into(),
    }
}

fn recover() -> Value {
    json!({"workspace_action":"link_with_key","secret_key":KEY,"access":{"admin":true,"tool":false}})
}

fn details(name: &str, admin: bool, tool: bool) -> Value {
    json!({"name":name, "access":{"admin":admin,"tool":tool}})
}

struct Fixture {
    directory: TempDir,
    workspace_id: String,
    service: WorkspaceService,
}

impl Fixture {
    fn new() -> Self {
        let directory = TempDir::new().unwrap();
        let workspace_id = uuid::Uuid::new_v4().to_string();
        let server = DeviceService::test_service_in(directory.0.join("host"), "Test service");
        let service = WorkspaceService::load(directory.0.clone(), server).unwrap();
        let fixture = Self {
            directory,
            workspace_id,
            service,
        };
        fixture.call(
            &device("owner"),
            json!({
                "workspace_action":"create",
                "recovery_verifier":format!("{:x}", Sha256::digest(KEY))
            }),
        );
        fixture
    }

    fn call(&self, actor: &Target, mut request: Value) -> Value {
        request["workspace_id"] = json!(self.workspace_id);
        self.service.handle(actor.clone(), request).unwrap()
    }

    fn devices(&self) -> Value {
        self.call(&device("owner"), json!({"workspace_action":"access"}))
    }

    fn update(&self, target: &Target, previous: &Value, updated: &Value) -> Value {
        json!({
            "workspace_action":"update_device",
            "workspace_id":self.workspace_id,
            "change":{"device_id":target.id,"previous":previous,"updated":updated}
        })
    }

    fn reload(&self) -> WorkspaceService {
        let host = DeviceService::test_service_in(self.directory.0.join("next"), "Test service");
        WorkspaceService::load(self.directory.0.clone(), host).unwrap()
    }
}
