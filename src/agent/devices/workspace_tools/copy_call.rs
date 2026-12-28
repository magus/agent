use super::tool_caller::ToolCaller;
use super::tool_outcome::ToolOutcome;
use super::workspace_tools::WorkspaceTools;
use crate::devices::file_transfer::{
    Channel, CopyRequest, Endpoint, FilePlace, StreamRequest, copy_files, serve_transfer,
};
use crate::devices::tool_call::{RunningCall, ToolReply, ToolStatus};
use crate::devices::workspace_link::LinkChannel;
use serde::Deserialize;
use serde_json::{Value, json};
use std::io;
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

const OFFLINE: &str = "A Mac in this copy is offline, so nothing was copied. Open Agent on it, \
                       then try again.";

impl WorkspaceTools {
    /// Copies run on the service, which moves the bytes between its Macs.
    pub(super) fn start_copy(
        self: &Arc<Self>,
        caller: &ToolCaller,
        id: &str,
        request: CopyRequest,
        wait: Duration,
    ) -> io::Result<ToolOutcome> {
        // Nothing is saved for an offline Mac, so the same handle works once it is back.
        let is_offline =
            |device: &&str| *device != "local" && !self.service.links.is_connected(device);
        if self.calls.saved(id)?.is_none() && device_list(&request).iter().any(is_offline) {
            return Ok(ToolReply::failed(OFFLINE).into());
        }
        let saved = json!({"copy": request});
        let tools = self.clone();
        let copy_caller = caller.clone();
        self.calls.start(id, saved.clone(), move |call| {
            tools.copy(&copy_caller, &request, call)
        })?;
        self.wait_for_copy(caller, id, &saved, wait)
    }

    pub(super) fn wait_for_copy(
        &self,
        caller: &ToolCaller,
        id: &str,
        saved: &Value,
        wait: Duration,
    ) -> io::Result<ToolOutcome> {
        self.check_access(caller, &CopyRequest::deserialize(&saved["copy"])?)?;
        self.calls
            .wait(id, wait)?
            .map(ToolOutcome::from)
            .ok_or_else(|| io::Error::other("The copy was not saved."))
    }

    fn check_access(&self, caller: &ToolCaller, request: &CopyRequest) -> io::Result<()> {
        for device in device_list(request) {
            if device != "local" {
                self.send(caller, device, &mut || Ok(()))?;
            }
        }
        Ok(())
    }

    fn copy(&self, caller: &ToolCaller, request: &CopyRequest, call: &RunningCall) -> ToolReply {
        let check = || {
            if call.cancelled() {
                return Err(io::Error::other("Cancelled. The destination is unchanged."));
            }
            self.check_access(caller, request)
        };
        let copied = thread::scope(|scope| {
            let open = |endpoint: &Endpoint, request: StreamRequest| {
                if endpoint.device != "local" {
                    let link = self
                        .service
                        .links
                        .wait_for(&endpoint.device, Duration::ZERO)
                        .ok_or_else(|| {
                            io::Error::other("A Mac in this copy went offline. Nothing was copied.")
                        })?;
                    let channel = LinkChannel::open(link, request)?;
                    return Ok(Box::new(channel) as Box<dyn Channel>);
                }
                let (near, mut far) = UnixStream::pair()?;
                scope.spawn(move || {
                    let place = FilePlace::Folder {
                        path: self.transfers.clone(),
                        changes: &self.transfer_changes,
                    };
                    let _ = serve_transfer(&mut far, &place, request, &|| Ok(()));
                });
                Ok(Box::new(near) as Box<dyn Channel>)
            };
            copy_files(request, open, check)
        });
        match copied {
            Ok(receipt) => ToolReply::completed(receipt),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {
                ToolReply::interrupted(error)
            }
            Err(error) if call.cancelled() => {
                ToolReply::without_output(ToolStatus::Cancelled, error)
            }
            Err(error) => ToolReply::failed(error),
        }
    }
}

fn device_list(request: &CopyRequest) -> [&str; 2] {
    [&request.source.device, &request.destination.device]
}
