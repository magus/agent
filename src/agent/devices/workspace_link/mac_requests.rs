use super::link_message::{LinkRequest, ReplyHeader, RequestHeader, decode, encode};
use crate::devices::device_tools::DeviceTools;
use crate::devices::file_transfer::{FilePlace, serve_transfer};
use crate::devices::tool_store::ToolStore;
use serde_json::Value;
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tokio::sync::mpsc::UnboundedSender;

/// How long a cancelled command gets to stop before the reply says it is still running.
const STOP_WAIT: Duration = Duration::from_secs(2);

/// Answers the service's requests on this Mac.
pub(super) struct MacRequests {
    tools: Arc<ToolStore>,
    outgoing: UnboundedSender<Vec<u8>>,
    /// Each open transfer writes to and reads from a thread that owns the files.
    transfer_by_id: HashMap<u64, Arc<UnixStream>>,
}

type Answer = io::Result<(Value, Vec<u8>)>;

impl MacRequests {
    pub fn new(tools: Arc<ToolStore>, outgoing: UnboundedSender<Vec<u8>>) -> Self {
        Self {
            tools,
            outgoing,
            transfer_by_id: HashMap::new(),
        }
    }

    pub fn receive(&mut self, message: &[u8]) {
        let Ok((header, bytes)) = decode::<RequestHeader<LinkRequest>>(message) else {
            return;
        };
        let tools = self.tools.clone();
        match header.request {
            LinkRequest::Info => self.answer(header.id, move || {
                let device_tools = DeviceTools::execution_device(tools.computer_status());
                Ok((serde_json::to_value(device_tools)?, Vec::new()))
            }),
            LinkRequest::Start {
                call,
                tool,
                wait_ms,
            } => {
                // Start before reading the next message. This Mac reconnects only after it has
                // started everything it received, so a later check never misses a call.
                let started = tools.start(&call, tool);
                self.answer(header.id, move || {
                    // An error here means nothing ran, so the same call can be sent again.
                    started?;
                    tool_answer(&tools, &call, Duration::from_millis(wait_ms))
                });
            }
            LinkRequest::Check { call, wait_ms } => self.answer(header.id, move || {
                tool_answer(&tools, &call, Duration::from_millis(wait_ms))
            }),
            LinkRequest::Cancel { call } => self.answer(header.id, move || {
                tools.cancel(&call);
                tool_answer(&tools, &call, STOP_WAIT)
            }),
            LinkRequest::OpenTransfer { transfer, request } => {
                let opened = UnixStream::pair().map(|(near, mut far)| {
                    self.transfer_by_id.insert(transfer, Arc::new(near));
                    thread::spawn(move || {
                        let _ = serve_transfer(&mut far, &FilePlace::Anywhere, request, &|| Ok(()));
                    });
                });
                self.answer(header.id, move || opened.map(|()| Default::default()));
            }
            LinkRequest::ReadTransfer { transfer, size } => {
                let files = self.transfer(transfer);
                self.answer(header.id, move || {
                    let mut bytes = Vec::new();
                    (&*files?).take(size as u64).read_to_end(&mut bytes)?;
                    Ok((Value::Null, bytes))
                });
            }
            LinkRequest::WriteTransfer { transfer } => {
                let files = self.transfer(transfer);
                let bytes = bytes.to_vec();
                self.answer(header.id, move || {
                    (&*files?).write_all(&bytes)?;
                    Ok(Default::default())
                });
            }
            LinkRequest::CloseTransfer { transfer } => {
                self.transfer_by_id.remove(&transfer);
            }
        }
    }

    fn transfer(&self, id: u64) -> io::Result<Arc<UnixStream>> {
        self.transfer_by_id
            .get(&id)
            .cloned()
            .ok_or_else(|| io::Error::other("This transfer is not open."))
    }

    /// Works on its own thread, so a long wait never holds up other requests.
    fn answer(&self, id: u64, work: impl FnOnce() -> Answer + Send + 'static) {
        let outgoing = self.outgoing.clone();
        thread::spawn(move || {
            let (header, bytes) = match work() {
                Ok((result, bytes)) => {
                    let error = None;
                    (ReplyHeader { id, result, error }, bytes)
                }
                Err(error) => {
                    let result = Value::Null;
                    let error = Some(error.to_string());
                    (ReplyHeader { id, result, error }, Vec::new())
                }
            };
            if let Ok(message) = encode(&header, &bytes) {
                let _ = outgoing.send(message);
            }
        });
    }
}

/// Null means this Mac never received the call. A finished screenshot follows as bytes.
fn tool_answer(tools: &ToolStore, call: &str, wait: Duration) -> Answer {
    let Some(reply) = tools.wait(call, wait)? else {
        return Ok(Default::default());
    };
    let screenshot = tools.screenshot(&reply)?.unwrap_or_default();
    Ok((serde_json::to_value(reply)?, screenshot))
}
