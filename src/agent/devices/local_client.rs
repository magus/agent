use super::device_service::{DeviceService, RemoteRequest, response};
use super::transport;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::io;
use std::net::SocketAddr;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

pub(crate) fn run(path: &str) -> io::Result<()> {
    run_at(path, &crate::platform::runtime_dir()?)
}

pub(crate) fn run_at(path: &str, runtime_dir: &Path) -> io::Result<()> {
    let request: LocalRequest = serde_json::from_slice(&fs::read(path)?)?;
    run_request(request, runtime_dir)
}

pub(crate) fn run_copy(path: &str) -> io::Result<()> {
    run_copy_at(path, &crate::platform::runtime_dir()?)
}

fn run_copy_at(path: &str, runtime_dir: &Path) -> io::Result<()> {
    let copy = serde_json::from_slice(&fs::read(path)?)?;
    run_request(LocalRequest::Copy(copy), runtime_dir)
}

fn run_request(request: LocalRequest, runtime_dir: &Path) -> io::Result<()> {
    let mut stream = UnixStream::connect(runtime_dir.join("devices.sock"))?;
    if !matches!(request, LocalRequest::Copy(_)) {
        stream.set_read_timeout(Some(Duration::from_secs(40)))?;
    }
    transport::send(&mut stream, &request)?;
    let response: Value = transport::receive(&mut stream)?;
    println!("{}", serde_json::to_string_pretty(&response)?);
    if response["ok"] != true {
        return Err(io::Error::other("Device command failed"));
    }
    Ok(())
}

pub(crate) fn start(service: Arc<DeviceService>, runtime_dir: &Path) -> io::Result<()> {
    let path = runtime_dir.join("devices.sock");
    if let Ok(metadata) = fs::symlink_metadata(&path) {
        if UnixStream::connect(&path).is_ok() {
            return Err(io::Error::other("Agent device service is already running"));
        }
        if !metadata.file_type().is_socket() || metadata.uid() != unsafe { libc::getuid() } {
            return Err(io::Error::other("Unexpected device socket path"));
        }
        fs::remove_file(&path)?;
    }
    let listener = UnixListener::bind(&path)?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    std::thread::Builder::new()
        .name("device-admin".into())
        .spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let service = service.clone();
                std::thread::spawn(move || {
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(40)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(40)));
                    let result = transport::receive::<LocalRequest>(&mut stream)
                        .and_then(|request| dispatch(&service, request));
                    let _ = transport::send(&mut stream, &response(result));
                });
            }
        })?;
    Ok(())
}

fn dispatch(service: &Arc<DeviceService>, request: LocalRequest) -> io::Result<Value> {
    match request {
        LocalRequest::Copy(request) => service.copy_from_cli(request),
        LocalRequest::List => Ok(service.snapshot()),
        LocalRequest::Configure { address, name } => service.configure(address, name),
        LocalRequest::Invite => service.invite(),
        LocalRequest::Pair { invitation } => service.pair(&invitation),
        LocalRequest::Approve { id } => service.approve(&id),
        LocalRequest::RevokeAccess { id } => service.revoke_access(&id),
        LocalRequest::RemoveTarget { id } => service.remove_target(&id),
        LocalRequest::Decline { id } => service.decline(&id),
        LocalRequest::AllowRequests { id } => service.allow_requests(&id),
        LocalRequest::RenamePeer { id, name } => service.rename_peer(&id, name.as_deref()),
        LocalRequest::Rename { name } => service.rename(name),
        LocalRequest::Discover => service.discover(),
        LocalRequest::FindDevice { host } => service.find_device(&host),
        LocalRequest::UseSystemName => service.use_system_name(),
        LocalRequest::RequestAccess { id } => service.request_access(&id),
        LocalRequest::Call { host, request } => service.call(&host, request),
    }
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
enum LocalRequest {
    Copy(super::CopyRequest),
    List,
    Configure {
        address: SocketAddr,
        name: String,
    },
    Invite,
    Pair {
        invitation: String,
    },
    Approve {
        id: String,
    },
    RevokeAccess {
        id: String,
    },
    RemoveTarget {
        id: String,
    },
    Decline {
        id: String,
    },
    AllowRequests {
        id: String,
    },
    RenamePeer {
        id: String,
        name: Option<String>,
    },
    Rename {
        name: String,
    },
    Discover,
    FindDevice {
        host: String,
    },
    UseSystemName,
    RequestAccess {
        id: String,
    },
    Call {
        host: String,
        request: RemoteRequest,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_cli_sends_the_request_through_the_admin_socket() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().simple().to_string());
        fs::create_dir(&root).unwrap();
        let source = root.join("source");
        let destination = root.join("destination");
        fs::write(&source, b"CLI test").unwrap();
        let request =
            serde_json::json!({"source":{"path":source},"destination":{"path":destination}});
        let path = root.join("copy.json");
        fs::write(&path, serde_json::to_vec(&request).unwrap()).unwrap();
        let service = crate::devices::device_with_kind("Mac", true);
        start(service, &root).unwrap();

        run_copy_at(path.to_str().unwrap(), &root).unwrap();
        assert_eq!(fs::read(destination).unwrap(), b"CLI test");
        assert!(run_copy_at(path.to_str().unwrap(), &root).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
