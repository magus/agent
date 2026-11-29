use super::workspace_service::WorkspaceService;
use crate::devices::DeviceService;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;

pub(crate) fn run() -> io::Result<()> {
    let directory = crate::platform::runtime_dir()?.join("service");
    fs::create_dir_all(&directory)?;
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700))?;

    let device_service = DeviceService::load_central(directory.clone())?;
    let service = WorkspaceService::load(directory.clone(), device_service.clone())?;
    *device_service.service_handler.lock().unwrap() = Some(Arc::new(move |sender, request| {
        service.handle(sender, request)
    }));
    crate::devices::start_admin(device_service, &directory)?;

    loop {
        std::thread::park();
    }
}
