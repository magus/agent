use super::device_pairing::Invitation;
use super::device_service::DeviceService;
use super::remote_request::*;
use crate::core::temp_dir::TempDir;
use crate::devices::device_store::DeviceStore;
use crate::devices::identity::Identity;
use crate::devices::tool_store::{Tool, ToolStore};
use crate::devices::transport;
use crate::protocol::certificate_fingerprint;
use base64::Engine;
use serde_json::json;
use std::collections::HashMap;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn device(name: &str) -> Arc<DeviceService> {
    device_with_kind(name, true)
}

pub(crate) fn device_with_kind(name: &str, execution_device: bool) -> Arc<DeviceService> {
    device_with_identity(name, execution_device, Identity::generate().unwrap())
}

pub(crate) fn replacement_service(original: &DeviceService) -> Arc<DeviceService> {
    let backup = serde_json::to_vec(&original.identity).unwrap();
    device_with_identity(
        "restored host",
        false,
        serde_json::from_slice(&backup).unwrap(),
    )
}

fn device_with_identity(
    name: &str,
    execution_device: bool,
    identity: Identity,
) -> Arc<DeviceService> {
    // Device listeners can outlive the test. Remove their files when the test thread exits.
    thread_local! {
        static ROOT: TempDir = TempDir::new().unwrap();
    }

    let id = uuid::Uuid::new_v4().to_string();
    let directory = ROOT.with(|root| root.0.join(id));
    test_device_in(directory, name, execution_device, identity)
}

#[test]
fn device_files_are_removed_when_the_test_thread_ends() {
    let directory = std::thread::spawn(|| {
        let device = device("temporary");
        let directory = device.directory().to_owned();
        assert!(directory.is_dir());
        directory
    })
    .join()
    .unwrap();

    assert!(!directory.exists());
}

fn test_device_in(
    directory: PathBuf,
    name: &str,
    execution_device: bool,
    identity: Identity,
) -> Arc<DeviceService> {
    std::fs::create_dir_all(&directory).unwrap();
    let id = certificate_fingerprint(&identity.certificate);
    let tools = execution_device.then(|| ToolStore::load(directory.clone(), id).unwrap());
    let store_path = Some(directory.join("devices.json"));
    start_test_device(name, identity, store_path, tools)
}

fn start_test_device(
    name: &str,
    identity: Identity,
    store_path: Option<PathBuf>,
    tools: Option<Arc<ToolStore>>,
) -> Arc<DeviceService> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let service = Arc::new(DeviceService {
        port: address.port(),
        identity,
        store: Mutex::new(DeviceStore::default()),
        #[cfg(not(target_os = "ios"))]
        transfers: Default::default(),
        store_path,
        invitation_by_secret: Mutex::new(HashMap::new()),
        pending_by_id: Mutex::new(HashMap::new()),
        listening: Mutex::new(Some(address)),
        candidate_by_id: Mutex::new(HashMap::new()),
        status_by_id: Mutex::new(HashMap::new()),
        connection_status: Mutex::new(String::new()),
        tools,
        service_handler: Mutex::new(None),
    });
    service.accept_connections(listener).unwrap();
    service.configure(address, name.into()).unwrap();
    service
}

impl DeviceService {
    /// Like the installed service, this keeps no device file or tool requests.
    pub(crate) fn test_service(name: &str) -> Arc<Self> {
        start_test_device(name, Identity::generate().unwrap(), None, None)
    }

    fn directory(&self) -> &Path {
        self.store_path.as_ref().unwrap().parent().unwrap()
    }

    fn saved_store(&self) -> DeviceStore {
        DeviceStore::load(self.store_path.as_ref().unwrap()).unwrap()
    }

    // Route this disposable target to a closed loopback port until it announces its address again.
    pub(crate) fn disconnect_test_target(&self, device: &str) -> std::net::SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let offline = listener.local_addr().unwrap();
        let mut store = self.store.lock().unwrap();
        let peer = store
            .peer_list
            .iter_mut()
            .find(|peer| peer.device.id() == device)
            .unwrap();
        peer.device.address = offline;
        offline
    }
}

#[test]
fn device_view_preserves_directional_access_after_revocation() {
    let first = device("first");
    let second = device("second");
    pair(&first, &second);
    pair(&second, &first);
    let second_id = certificate_fingerprint(&second.identity.certificate);

    first.revoke_access(&second_id).unwrap();
    let view = serde_json::to_value(first.view()).unwrap();
    let connection = &view["device_list"][0];
    assert_eq!(view["device_list"].as_array().unwrap().len(), 1);
    assert_eq!(connection["id"], second_id);
    assert_eq!(connection["name"], "second");
    assert_eq!(connection["outgoing"], true);
    assert_eq!(connection["incoming"], false);
    assert_eq!(connection["blocked"], true);
    assert!(connection.get("certificate").is_none());
}

#[test]
fn central_endpoint_requires_pairing_and_does_not_expose_local_tools() {
    let client = device("client");
    let central = device_with_kind("central", false);
    *central.service_handler.lock().unwrap() =
        Some(Arc::new(|sender, _| Ok(json!({"sender":sender.id}))));
    let central_id = certificate_fingerprint(&central.identity.certificate);
    assert!(
        client
            .call(
                &central_id,
                RemoteRequest::Service {
                    request: json!({"action":"list"})
                }
            )
            .is_err()
    );
    pair(&client, &central);
    let result = client
        .call(
            &central_id,
            RemoteRequest::Service {
                request: json!({"action":"list"}),
            },
        )
        .unwrap();
    assert_eq!(
        result["sender"],
        certificate_fingerprint(&client.identity.certificate)
    );
    let shell = Tool::Shell {
        command: "echo forbidden".into(),
        cwd: "/".into(),
        timeout_seconds: 10,
    };
    assert!(
        client
            .call(
                &central_id,
                RemoteRequest::Submit {
                    id: uuid::Uuid::new_v4().to_string(),
                    tool: shell
                }
            )
            .is_err()
    );
    let connection = super::super::ToolConnection::new(central.clone());
    assert!(connection.target_list().is_empty());
    assert!(connection.info(&central_id).is_err());
    central
        .revoke_access(&certificate_fingerprint(&client.identity.certificate))
        .unwrap();
    assert!(
        client
            .call(
                &central_id,
                RemoteRequest::Service {
                    request: json!({"action":"list"})
                }
            )
            .is_err()
    );
}

fn pair(controller: &Arc<DeviceService>, target: &DeviceService) {
    let invitation = target.invite().unwrap();
    controller
        .pair(invitation["invitation"].as_str().unwrap())
        .unwrap();
    target
        .approve(&certificate_fingerprint(&controller.identity.certificate))
        .unwrap();
}

#[test]
fn removing_one_direction_preserves_the_other() {
    let first = device("first");
    let second = device("second");
    pair(&first, &second);
    pair(&second, &first);
    let first_id = certificate_fingerprint(&first.identity.certificate);
    let second_id = certificate_fingerprint(&second.identity.certificate);

    let connection = crate::devices::ToolConnection::new(first.clone());
    assert_eq!(connection.local_device().id, first_id);
    assert_eq!(connection.local_device().name, "first");
    assert!(
        connection
            .target_list()
            .iter()
            .any(|device| device.id == second_id)
    );

    first.revoke_access(&second_id).unwrap();
    assert!(first.call("second", RemoteRequest::Info).is_ok());
    assert!(second.call("first", RemoteRequest::Info).is_err());

    assert!(first.approve(&second_id).is_err());
    first.allow_requests(&second_id).unwrap();
    pair(&second, &first);
    first.remove_target(&second_id).unwrap();
    let target_list = connection.target_list();
    assert_eq!(target_list.len(), 1);
    assert_eq!(target_list[0].id, first_id);
    assert!(first.call("second", RemoteRequest::Info).is_err());
    assert!(second.call("first", RemoteRequest::Info).is_ok());
    let saved = first.saved_store();
    assert!(saved.peer_list[0].may_control_us);
    assert!(!saved.peer_list[0].target);
    assert!(second.store.lock().unwrap().peer(&first_id).is_ok());
}

#[test]
fn declined_requests_stay_declined_after_retry_and_reload() {
    let first = device("first");
    let second = device("second");
    let invitation = second.invite().unwrap();
    let invitation = invitation["invitation"].as_str().unwrap();
    let id = certificate_fingerprint(&first.identity.certificate);
    first.pair(invitation).unwrap();
    first.pair(invitation).unwrap();
    assert_eq!(second.pending_by_id.lock().unwrap().len(), 1);

    second.decline(&id).unwrap();
    *second.store.lock().unwrap() = second.saved_store();
    assert_eq!(first.pair(invitation).unwrap()["status"], "Declined");
    assert!(second.pending_by_id.lock().unwrap().is_empty());
    assert!(first.call("second", RemoteRequest::Info).is_err());
}

#[test]
fn pairing_requires_the_requesting_endpoint_to_hold_its_private_key() {
    let first = device("first");
    let impostor = device("impostor");
    let mut claimed = first.local_device().unwrap();
    claimed.address = impostor.local_device().unwrap().address;
    assert!(first.verify_device(claimed).is_err());
    assert!(
        first
            .dispatch(
                None,
                RemoteRequest::RequestAccess {
                    device: impostor.local_device().unwrap(),
                }
            )
            .is_err()
    );
}

#[test]
fn pairing_is_directional_persistent_and_revocable() {
    let controller = device("controller");
    let target = device("target");
    let invitation = target.invite().unwrap();
    controller
        .pair(invitation["invitation"].as_str().unwrap())
        .unwrap();
    assert!(controller.call("target", RemoteRequest::Info).is_err());
    let controller_id = certificate_fingerprint(&controller.identity.certificate);
    target.approve(&controller_id).unwrap();
    assert_eq!(
        controller.call("target", RemoteRequest::Info).unwrap()["tool_list"],
        json!(["shell", "copy"])
    );
    assert!(target.call("controller", RemoteRequest::Info).is_err());
    *target.store.lock().unwrap() = target.saved_store();
    *controller.store.lock().unwrap() = controller.saved_store();
    assert!(controller.call("target", RemoteRequest::Info).is_ok());
    target.revoke_access(&controller_id).unwrap();
    assert!(controller.call("target", RemoteRequest::Info).is_err());
}

#[test]
fn anonymous_wrong_identity_and_wrong_server_are_rejected() {
    let controller = device("controller");
    let target = device("target");
    pair(&controller, &target);
    let address = target.local_device().unwrap().address;
    let mut anonymous =
        transport::connect(address, target.identity.certificate.clone(), None).unwrap();
    transport::send(&mut anonymous, &RemoteRequest::Info).unwrap();
    assert!(read_result(&mut anonymous).is_err());

    let impostor = Identity::generate().unwrap();
    let mut connection = transport::connect(
        address,
        target.identity.certificate.clone(),
        Some(&impostor),
    )
    .unwrap();
    let accepted = transport::send(&mut connection, &RemoteRequest::Info)
        .and_then(|_| read_result(&mut connection));
    assert!(accepted.is_err());

    let mut wrong_server = transport::connect(
        address,
        impostor.certificate.clone(),
        Some(&controller.identity),
    )
    .unwrap();
    assert!(transport::send(&mut wrong_server, &RemoteRequest::Info).is_err());
}

#[test]
fn invitations_expire_and_cannot_be_claimed_by_another_device() {
    let first = device("first");
    let second = device("second");
    let target = device("target");
    let invitation = target.invite().unwrap();
    let invitation = invitation["invitation"].as_str().unwrap();
    first.pair(invitation).unwrap();
    assert!(second.pair(invitation).is_err());
    for entry in target.invitation_by_secret.lock().unwrap().values_mut() {
        entry.created = Instant::now() - Duration::from_secs(601);
    }
    assert!(first.pair(invitation).is_err());
}

#[test]
fn malformed_certificate_cannot_poison_pairing() {
    let controller = device("controller");
    let target = device("target");
    let invitation = target.invite().unwrap();
    let encoded = invitation["invitation"].as_str().unwrap();
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(encoded)
        .unwrap();
    let invitation: Invitation = serde_json::from_slice(&bytes).unwrap();
    let mut device = controller.local_device().unwrap();
    device.certificate = vec![1, 2, 3];
    assert!(
        target
            .dispatch(
                None,
                RemoteRequest::Pair {
                    secret: invitation.secret,
                    device
                }
            )
            .is_err()
    );
    assert!(target.pending_by_id.lock().unwrap().is_empty());
    controller.pair(encoded).unwrap();
}

#[test]
fn remote_shell_survives_disconnect_and_duplicate_submission() {
    let controller = device("controller");
    let target = device("target");
    pair(&controller, &target);
    let id = uuid::Uuid::new_v4().to_string();
    let directory = target.directory().to_path_buf();
    let tool = Tool::Shell {
        command: "sleep 0.2; printf x >> count; printf done".into(),
        cwd: directory.clone(),
        timeout_seconds: 10,
    };
    let submit = || RemoteRequest::Submit {
        id: id.clone(),
        tool: tool.clone(),
    };
    assert_eq!(
        controller.call("target", submit()).unwrap()["status"],
        "running"
    );
    controller.call("target", submit()).unwrap();
    let started = Instant::now();
    loop {
        let job = controller
            .call("target", RemoteRequest::Status { id: id.clone() })
            .unwrap();
        if job["status"] != "running" {
            assert_eq!(job["result"]["stdout"], "done");
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(25));
    }
    controller.call("target", submit()).unwrap();
    assert_eq!(std::fs::read(directory.join("count")).unwrap(), b"x");
    let reloaded = ToolStore::load(directory, target.local_target().id).unwrap();
    let job = reloaded
        .get(
            &certificate_fingerprint(&controller.identity.certificate),
            &id,
        )
        .unwrap();
    assert_eq!(job.status, "completed");
    assert!(reloaded.get("another-device", &id).is_err());
    assert!(
        controller
            .call(
                "target",
                RemoteRequest::Submit {
                    id,
                    tool: Tool::Shell {
                        command: "true".into(),
                        cwd: PathBuf::from("/tmp"),
                        timeout_seconds: 1
                    }
                }
            )
            .is_err()
    );
}

#[test]
fn remote_shell_can_be_cancelled_and_revocation_blocks_new_tools() {
    let controller = device("controller");
    let target = device("target");
    pair(&controller, &target);
    let id = uuid::Uuid::new_v4().to_string();
    let tool = Tool::Shell {
        command: "sleep 30".into(),
        cwd: PathBuf::from("/tmp"),
        timeout_seconds: 60,
    };
    controller
        .call(
            "target",
            RemoteRequest::Submit {
                id: id.clone(),
                tool: tool.clone(),
            },
        )
        .unwrap();
    controller
        .call("target", RemoteRequest::Cancel { id: id.clone() })
        .unwrap();
    let started = Instant::now();
    loop {
        let job = controller
            .call("target", RemoteRequest::Status { id: id.clone() })
            .unwrap();
        if job["status"] != "running" {
            assert_eq!(job["status"], "cancelled");
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(25));
    }
    target
        .revoke_access(&certificate_fingerprint(&controller.identity.certificate))
        .unwrap();
    assert!(
        controller
            .call(
                "target",
                RemoteRequest::Submit {
                    id: uuid::Uuid::new_v4().to_string(),
                    tool
                }
            )
            .is_err()
    );
}

#[test]
fn paired_copy_upload_download_and_relay_large_executable_tree() {
    use crate::devices::CopyRequest;
    use sha2::{Digest, Sha256};
    use std::io::{Read, Write};
    use std::os::unix::fs::PermissionsExt;

    let controller = device("controller");
    let first = device("source Mac");
    let second = device_with_kind("phone", false);
    pair(&controller, &first);
    pair(&controller, &second);

    let root = controller.directory();
    let source = root.join("original");
    let remote_path = first.directory().join("uploaded");
    let download = root.join("downloaded");
    std::fs::create_dir(&source).unwrap();
    let executable = source.join("run");
    let block = vec![0x5a; 1024 * 1024];
    let mut hash = Sha256::new();
    let mut file = std::fs::File::create(&executable).unwrap();
    for _ in 0..65 {
        file.write_all(&block).unwrap();
        hash.update(&block);
    }
    drop(file);
    std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o751)).unwrap();

    let copy = |source: serde_json::Value, destination: serde_json::Value| {
        let request: CopyRequest = serde_json::from_value(json!({
            "source":source, "destination":destination
        }))
        .unwrap();
        controller.copy_files(&request, || Ok(()))
    };
    let local = json!({"path":source});
    let first_endpoint = json!({"device":first.local_target().id, "path":remote_path});
    let second_endpoint = json!({"device":second.local_target().id, "path":"/received"});
    let upload = copy(local.clone(), first_endpoint.clone()).unwrap();
    let relay = copy(first_endpoint.clone(), second_endpoint.clone()).unwrap();
    let result = copy(second_endpoint.clone(), json!({"path":download})).unwrap();
    for receipt in [&upload, &relay, &result] {
        assert_eq!(receipt["file_count"], 1);
        assert_eq!(receipt["size"], 65 * 1024 * 1024);
        assert_eq!(receipt["sha256"], upload["sha256"]);
    }

    let expected = hash.finalize();
    for path in [
        remote_path.clone(),
        second.directory().join("transfers/received"),
        download,
    ] {
        let mut file = std::fs::File::open(path.join("run")).unwrap();
        assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o751);
        let mut actual = Sha256::new();
        let mut buffer = [0u8; 16 * 1024];
        loop {
            let count = file.read(&mut buffer).unwrap();
            if count == 0 {
                break;
            }
            actual.update(&buffer[..count]);
        }
        assert_eq!(actual.finalize(), expected);
    }

    assert!(
        copy(local.clone(), first_endpoint)
            .unwrap_err()
            .to_string()
            .contains("already exists")
    );
    let escape = json!({"device":second.local_target().id, "path":"../devices.json"});
    assert!(
        copy(local.clone(), escape)
            .unwrap_err()
            .to_string()
            .contains("transfers folder")
    );
    second.revoke_access(&controller.local_target().id).unwrap();
    assert!(copy(second_endpoint, json!({"path":root.join("denied")})).is_err());

    for service in [controller, first, second] {
        std::fs::remove_dir_all(service.directory()).unwrap();
    }
}

#[test]
fn registered_names_survive_pairing_refresh_and_restore_the_reported_name() {
    let controller = device("controller");
    let target = device("Reported Mac");
    pair(&controller, &target);
    let id = target.local_target().id;
    let display = || serde_json::to_value(controller.view()).unwrap()["device_list"][0].clone();
    assert_eq!(display()["name"], "Reported Mac");
    assert!(display()["name_override"].is_null());

    controller.rename_peer(&id, Some("  Studio Mac  ")).unwrap();
    assert_eq!(display()["name"], "Studio Mac");
    assert!(controller.call("Studio Mac", RemoteRequest::Info).is_ok());
    assert!(target.call("controller", RemoteRequest::Info).is_err());

    target.rename("New reported name".into()).unwrap();
    let invitation = target.invite().unwrap();
    controller
        .pair(invitation["invitation"].as_str().unwrap())
        .unwrap();
    *controller.store.lock().unwrap() = controller.saved_store();
    assert_eq!(display()["name"], "Studio Mac");
    assert_eq!(display()["reported_name"], "New reported name");
    let chat_targets = controller.display_targets(vec![target.local_target()]);
    assert_eq!(chat_targets[0].name, "Studio Mac");
    assert_eq!(chat_targets[0].id, id);
    assert!(controller.rename_peer(&id, Some("  ")).is_err());
    assert_eq!(display()["name"], "Studio Mac");

    controller.rename_peer(&id, None).unwrap();
    assert_eq!(display()["name"], "New reported name");
    assert!(
        controller
            .call("New reported name", RemoteRequest::Info)
            .is_ok()
    );
}

#[test]
fn capture_reference_streams_only_one_file_from_the_selected_device() {
    let controller = device_with_kind("chat service", false);
    let target = device("mini");
    pair(&controller, &target);

    let host = target.local_target().id;
    let directory = target.directory();
    let path = directory.join("capture.jpg");
    let bytes = vec![0xa5; 540_000];
    std::fs::write(&path, &bytes).unwrap();

    let connection = crate::devices::ToolConnection::new(controller);
    let file = json!({"device":host, "path":path});
    assert_eq!(
        connection.read_capture(&host, &file, || Ok(())).unwrap(),
        bytes
    );

    let other = json!({"device":"local", "path":path});
    assert!(connection.read_capture(&host, &other, || Ok(())).is_err());
    let tree = json!({"device":host, "path":directory});
    assert!(connection.read_capture(&host, &tree, || Ok(())).is_err());
    let denied = || Err(std::io::Error::other("Access revoked"));
    assert!(connection.read_capture(&host, &file, denied).is_err());
}

#[test]
fn fresh_workspace_client_proves_identity_without_device_control() {
    let target = device_with_kind("workspace host", false);
    let client = device("new installation");
    let expected = client.local_target().id;
    *target.service_handler.lock().unwrap() = Some(Arc::new(move |sender, request| {
        assert_eq!(sender.id, expected);
        assert_eq!(request["workspace_action"], "memberships");
        Ok(json!({"workspace_list":[]}))
    }));
    let host = target.local_device().unwrap();
    let query = json!({"workspace_action":"memberships"});
    assert_eq!(
        client.configured_workspace_call(&host, query).unwrap(),
        json!({"workspace_list":[]})
    );
    assert!(target.store.lock().unwrap().peer_list.is_empty());
    assert!(client.store.lock().unwrap().peer_list.is_empty());
}

#[test]
fn idle_connections_do_not_block_new_ones() {
    let host = device_with_kind("workspace host", false);
    *host.service_handler.lock().unwrap() = Some(Arc::new(|_, _| Ok(json!({}))));
    let endpoint = host.local_device().unwrap();

    let connect = |_| std::net::TcpStream::connect(endpoint.address).unwrap();
    let idle_connections: Vec<_> = (0..32).map(connect).collect();

    let reply = device("client").configured_workspace_call(&endpoint, json!({}));
    assert_eq!(reply.unwrap(), json!({}));
    drop(idle_connections);
}
