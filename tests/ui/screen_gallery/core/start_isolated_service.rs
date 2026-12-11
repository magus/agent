use crate::devices::DeviceService;
use crate::service::workspace_service::WorkspaceService;
use serde_json::Value;
use std::{fs, io, path::Path, sync::Arc};

pub(super) fn start(
    directory: &Path,
    endpoint: &Path,
    after_request: impl Fn(Value, &mut Value) -> io::Result<()> + Send + Sync + 'static,
) -> io::Result<()> {
    serve(directory, endpoint, move |service, sender, request| {
        let mut reply = service.handle(sender, request.clone())?;
        after_request(request, &mut reply)?;
        Ok(reply)
    })
}

pub(super) fn serve(
    directory: &Path,
    endpoint: &Path,
    handle: impl Fn(&WorkspaceService, crate::protocol::Target, Value) -> io::Result<Value>
    + Send
    + Sync
    + 'static,
) -> io::Result<()> {
    let device = DeviceService::test_service_in(directory.join("device"), "Test service");
    let service = WorkspaceService::load(directory.to_owned(), device.clone())?;
    *device.service_handler.lock().unwrap() = Some(Arc::new(move |sender, request| {
        handle(&service, sender, request)
    }));

    let descriptor = serde_json::to_vec(&device.workspace_device()?)?;
    fs::write(endpoint, descriptor)
}
