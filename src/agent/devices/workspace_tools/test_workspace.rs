use super::{ToolCaller, WorkspaceTools};
use crate::core::temp_dir::TempDir;
use crate::devices::device_service::{DeviceService, device_with_kind};
use crate::devices::workspace_link::LinkedMac;
use serde_json::json;
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// A workspace with one connected Mac.
pub(crate) struct TestWorkspace {
    pub tools: Arc<WorkspaceTools>,
    pub mac: LinkedMac,
    pub allowed: Arc<AtomicBool>,
    pub directory: TempDir,
}

impl TestWorkspace {
    pub fn new() -> Self {
        let directory = TempDir::new().unwrap();
        let service = DeviceService::test_service("Test service");
        *service.service_handler.lock().unwrap() =
            Some(Arc::new(|_, _| Ok(json!({"allowed": true}))));
        let mac = LinkedMac::new(device_with_kind("Studio Mac", true), service.clone());
        let allowed = Arc::new(AtomicBool::new(true));

        let target = mac.mac.local_target();
        let id = target.id.clone();
        let grant = allowed.clone();
        let tools = WorkspaceTools::new(
            service,
            "test-workspace",
            &directory.0,
            move || vec![target.clone()],
            move |device, send| {
                if device != id || !grant.load(Ordering::SeqCst) {
                    return Err(io::Error::from(io::ErrorKind::PermissionDenied));
                }
                send()
            },
        );
        Self {
            tools,
            mac,
            allowed,
            directory,
        }
    }

    /// A caller that may use every device in the workspace.
    pub fn caller(&self, id: &str) -> ToolCaller {
        ToolCaller {
            id: id.into(),
            send_with_access: Arc::new(|_, send| send()),
            uses_transfers: true,
        }
    }
}
