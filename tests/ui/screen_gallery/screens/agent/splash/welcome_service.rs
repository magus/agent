use crate::devices::DeviceService;
use crate::service::workspace_service::WorkspaceService;
use std::io;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub(super) fn start(directory: &Path, endpoint: &Path) -> io::Result<()> {
    let device = DeviceService::test_service_in(directory.join("device"), "Test service");
    let service = WorkspaceService::load(directory.to_owned(), device.clone())?;
    let first_request = AtomicBool::new(true);

    *device.service_handler.lock().unwrap() = Some(Arc::new(move |sender, request| {
        if request["workspace_action"] != "memberships" {
            return Err(io::Error::other("Unexpected request during Welcome"));
        }
        if first_request.swap(false, Ordering::SeqCst) {
            return Err(io::Error::other("Service starting"));
        }

        service.handle(sender, request)
    }));

    let descriptor = serde_json::to_vec(&device.workspace_device()?)?;
    std::fs::write(endpoint, descriptor)
}
