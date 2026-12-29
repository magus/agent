use super::chatgpt::saved_logins;
use super::service_paths::{service_directory, service_socket};
use super::workspace_service::WorkspaceService;
use crate::devices::{DeviceService, keep_deleting_old_results, local_service_file, start_admin};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use std::{fs, io, thread};

pub fn run() -> io::Result<()> {
    let directory = service_directory()?;
    let device_service = DeviceService::load_central()?;
    let service = Arc::new(WorkspaceService::load(&directory, device_service.clone())?);
    let files = service.clone();
    keep_deleting_old_results(move || files.tool_call_folders())?;
    let handler = service.clone();
    *device_service.service_handler.lock().unwrap() = Some(Arc::new(move |sender, request| {
        handler.handle(sender, request)
    }));
    start_admin(device_service, &service_socket()?)?;

    // A local test service shares this Mac's ports and Keychain but not its workspaces.
    if local_service_file().is_none() {
        let test_client = directory.join("test_client.json");
        if let Err(error) = super::mcp::serve(service.clone(), test_client) {
            eprintln!("The MCP address is unavailable: {error}");
        }
        if let Err(error) = saved_logins().and_then(|ids| service.remove_leftover_logins(ids)) {
            eprintln!("Could not remove leftover ChatGPT logins: {error}");
        }
    }

    wait_until_deleted(&directory)?;
    // launchd starts the service again with an empty folder and a new socket.
    Err(io::Error::other("The service folder was deleted."))
}

fn wait_until_deleted(directory: &Path) -> io::Result<()> {
    let started_with = fs::metadata(directory)?.ino();
    loop {
        thread::sleep(Duration::from_secs(2));
        match fs::metadata(directory) {
            Ok(folder) if folder.ino() == started_with => {}
            Ok(_) => return Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        }
    }
}
