use super::link_message::{LinkRequest, ReplyHeader, RequestHeader, decode, encode};
use serde_json::Value;
use std::collections::HashMap;
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

/// The service's end of one Mac's connection.
pub(in crate::devices) struct ServiceLink {
    /// None once the connection has ended.
    open: Mutex<Option<OpenLink>>,
    next_id: AtomicU64,
}

struct OpenLink {
    outgoing: UnboundedSender<Vec<u8>>,
    waiting_by_id: HashMap<u64, SyncSender<io::Result<LinkAnswer>>>,
}

pub(in crate::devices) struct LinkAnswer {
    pub result: Value,
    pub bytes: Vec<u8>,
}

pub(in crate::devices) struct PendingAnswer {
    link: Arc<ServiceLink>,
    id: u64,
    answer: Receiver<io::Result<LinkAnswer>>,
}

impl ServiceLink {
    pub fn new() -> (Arc<Self>, UnboundedReceiver<Vec<u8>>) {
        let (outgoing, messages) = unbounded_channel();
        let open = OpenLink {
            outgoing,
            waiting_by_id: HashMap::new(),
        };
        let link = Self {
            open: Mutex::new(Some(open)),
            next_id: AtomicU64::new(1),
        };
        (Arc::new(link), messages)
    }

    pub fn is_open(&self) -> bool {
        self.open.lock().unwrap().is_some()
    }

    /// Ends the connection. Every waiting request learns that its answer is lost.
    pub fn close(&self) {
        *self.open.lock().unwrap() = None;
    }

    pub fn new_id(&self) -> u64 {
        self.next_id.fetch_add(1, Ordering::Relaxed)
    }

    /// Queues a request and returns at once.
    pub fn send(
        self: &Arc<Self>,
        request: &LinkRequest,
        bytes: &[u8],
    ) -> io::Result<PendingAnswer> {
        let id = self.new_id();
        let message = encode(&RequestHeader { id, request }, bytes)?;
        let (sender, answer) = sync_channel(1);
        let mut open = self.open.lock().unwrap();
        let link = open.as_mut().ok_or_else(connection_lost)?;
        link.outgoing.send(message).map_err(|_| connection_lost())?;
        link.waiting_by_id.insert(id, sender);
        Ok(PendingAnswer {
            link: self.clone(),
            id,
            answer,
        })
    }

    pub fn receive(&self, message: &[u8]) {
        let Ok((header, bytes)) = decode::<ReplyHeader>(message) else {
            return self.close();
        };
        let waiting = self
            .open
            .lock()
            .unwrap()
            .as_mut()
            .and_then(|link| link.waiting_by_id.remove(&header.id));
        if let Some(waiting) = waiting {
            let _ = waiting.send(match header.error {
                Some(error) => Err(io::Error::other(error)),
                None => Ok(LinkAnswer {
                    result: header.result,
                    bytes: bytes.to_vec(),
                }),
            });
        }
    }
}

impl PendingAnswer {
    /// Fails with `ConnectionAborted` or `TimedOut` when the Mac may have acted without answering.
    pub fn wait(self, timeout: Duration) -> io::Result<LinkAnswer> {
        match self.answer.recv_timeout(timeout) {
            Ok(answer) => answer,
            Err(RecvTimeoutError::Disconnected) => Err(connection_lost()),
            Err(RecvTimeoutError::Timeout) => {
                if let Some(link) = self.link.open.lock().unwrap().as_mut() {
                    link.waiting_by_id.remove(&self.id);
                }
                Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "The Mac did not answer in time.",
                ))
            }
        }
    }
}

fn connection_lost() -> io::Error {
    io::Error::new(
        io::ErrorKind::ConnectionAborted,
        "The connection to the Mac was lost.",
    )
}
