use super::local_request::LocalRequest;
use crate::devices::device_service::{DeviceService, response};
use crate::devices::transport;
use serde_json::Value;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use std::{fs, io};

pub(crate) fn start_admin(service: Arc<DeviceService>, socket: &Path) -> io::Result<()> {
    let path = super::admin_socket_path::admin_socket_path(socket)?;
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
        LocalRequest::Copy(request) => service.copy_between_paired_devices(&request),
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
