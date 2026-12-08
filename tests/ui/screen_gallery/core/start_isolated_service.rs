use crate::devices::DeviceService;
use crate::service::workspace_service::WorkspaceService;
use serde_json::Value;
use std::{fs, io, path::Path, sync::Arc};

pub(super) fn start(
    directory: &Path,
    endpoint: &Path,
    after_request: impl Fn(Value) -> io::Result<()> + Send + Sync + 'static,
) -> io::Result<()> {
    let device = DeviceService::test_service_in(directory.join("device"), "Test service");
    let service = WorkspaceService::load(directory.to_owned(), device.clone())?;

    *device.service_handler.lock().unwrap() = Some(Arc::new(move |sender, request| {
        let reply = service.handle(sender, request.clone())?;
        after_request(request)?;
        Ok(reply)
    }));

    let descriptor = serde_json::to_vec(&device.workspace_device()?)?;
    fs::write(endpoint, descriptor)
}
