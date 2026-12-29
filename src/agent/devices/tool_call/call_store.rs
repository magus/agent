use super::tool_reply::ToolReply;
use crate::devices::device_store::save_json;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

const RUNNING_LIMIT: usize = 16;

/// Saves each call before its work starts. A repeated ID returns that work and never runs it again,
/// even after a restart.
pub(crate) struct CallStore {
    directory: PathBuf,
    running_by_id: Mutex<HashMap<String, Arc<RunningCall>>>,
}

#[derive(Deserialize, Serialize)]
pub(crate) struct SavedCall {
    /// Null once the result is deleted.
    pub request: Value,
    pub reply: ToolReply,
}

impl SavedCall {
    pub fn is_expired(&self) -> bool {
        self.request.is_null()
    }
}

pub(crate) struct RunningCall {
    request: Value,
    reply: Mutex<ToolReply>,
    finished: Condvar,
    cancelled: AtomicBool,
    output: Mutex<Option<Box<dyn Fn() -> Value + Send>>>,
}

/// Names one call from its owner and the handle that owner chose. Two owners can use the same handle.
pub(crate) fn call_id(owner: &[&str], handle: &str) -> String {
    let mut hash = Sha256::new();
    for part in owner.iter().chain([&handle]) {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part);
    }
    format!("{:x}", hash.finalize())
}

impl CallStore {
    pub fn new(directory: PathBuf) -> Arc<Self> {
        Arc::new(Self {
            directory,
            running_by_id: Mutex::default(),
        })
    }

    /// Runs the work on its own thread, unless this ID already has a call.
    pub fn start(
        self: &Arc<Self>,
        id: &str,
        request: Value,
        work: impl FnOnce(&RunningCall) -> ToolReply + Send + 'static,
    ) -> io::Result<()> {
        let mut running_by_id = self.running_by_id.lock().unwrap();
        if let Some(saved) = self.saved(id)? {
            return same_request(&saved, &request);
        }
        if running_by_id.len() >= RUNNING_LIMIT {
            return Err(io::Error::other(
                "Too many calls are running. Wait for one or cancel it.",
            ));
        }

        self.save(id, &request, &ToolReply::running())?;
        let call = Arc::new(RunningCall {
            request,
            reply: Mutex::new(ToolReply::running()),
            finished: Condvar::new(),
            cancelled: AtomicBool::new(false),
            output: Mutex::default(),
        });
        running_by_id.insert(id.into(), call.clone());
        let store = self.clone();
        let id = id.to_owned();
        std::thread::spawn(move || {
            let reply = work(&call);
            store.finish(&id, &call.request, &reply);
            *call.reply.lock().unwrap() = reply;
            store.running_by_id.lock().unwrap().remove(&id);
            call.finished.notify_all();
        });
        Ok(())
    }

    /// Saves a call that another device runs. Returns its last known reply if it was already saved.
    pub fn record(&self, id: &str, request: &Value) -> io::Result<Option<ToolReply>> {
        let _changes = self.running_by_id.lock().unwrap();
        if let Some(saved) = self.saved(id)? {
            same_request(&saved, request)?;
            return Ok(Some(saved.reply));
        }
        self.save(id, request, &ToolReply::running())?;
        Ok(None)
    }

    pub fn finish(&self, id: &str, request: &Value, reply: &ToolReply) {
        // The work is done either way. After a restart, an unsaved result reads as interrupted.
        if let Err(error) = self.save(id, request, reply) {
            eprintln!("Could not save a tool result: {error}");
        }
    }

    /// Waits for the work to finish, or returns its progress when the time is up.
    pub fn wait(&self, id: &str, wait: Duration) -> io::Result<Option<ToolReply>> {
        let running = self.running_by_id.lock().unwrap().get(id).cloned();
        if let Some(call) = running {
            return Ok(Some(call.wait(wait)));
        }
        let Some(saved) = self.saved(id)? else {
            return Ok(None);
        };
        if !saved.reply.finished() {
            return Ok(Some(ToolReply::interrupted(
                "Agent stopped before saving the result. The work may have finished. \
                 Check its effects before doing it again.",
            )));
        }
        Ok(Some(saved.reply))
    }

    pub fn cancel(&self, id: &str) {
        if let Some(call) = self.running_by_id.lock().unwrap().get(id) {
            call.cancelled.store(true, Ordering::Relaxed);
        }
    }

    pub fn saved(&self, id: &str) -> io::Result<Option<SavedCall>> {
        match fs::read(self.path(id)?) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map(Some)
                .map_err(io::Error::other),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Kept beside the call, so a later check returns the same image.
    pub fn save_screenshot(&self, id: &str, image: &[u8]) -> io::Result<()> {
        fs::write(self.path(id)?.with_extension("jpg"), image)
    }

    pub fn saved_screenshot(&self, id: &str) -> io::Result<Option<Vec<u8>>> {
        match fs::read(self.path(id)?.with_extension("jpg")) {
            Ok(image) => Ok(Some(image)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn save(&self, id: &str, request: &Value, reply: &ToolReply) -> io::Result<()> {
        // Only this folder. A late save must not bring back a deleted workspace.
        match fs::create_dir(&self.directory) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
            _ => {}
        }
        let saved = serde_json::json!({"request": request, "reply": reply});
        save_json(&self.path(id)?, &saved)
    }

    fn path(&self, id: &str) -> io::Result<PathBuf> {
        if id.len() != 64 || !id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(io::Error::other("Invalid call ID"));
        }
        Ok(self.directory.join(format!("{id}.json")))
    }
}

impl RunningCall {
    pub fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    /// Says how to read the output while the work runs.
    pub fn show_output(&self, output: impl Fn() -> Value + Send + 'static) {
        *self.output.lock().unwrap() = Some(Box::new(output));
    }

    fn wait(&self, wait: Duration) -> ToolReply {
        let deadline = Instant::now() + wait;
        let mut reply = self.reply.lock().unwrap();
        while !reply.finished() {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                let mut progress = reply.clone();
                if let Some(output) = &*self.output.lock().unwrap() {
                    progress.output = output();
                }
                return progress;
            }
            reply = self.finished.wait_timeout(reply, left).unwrap().0;
        }
        reply.clone()
    }
}

fn same_request(saved: &SavedCall, request: &Value) -> io::Result<()> {
    // An expired call no longer says what it ran. Its reply says to use a new handle.
    if saved.is_expired() || saved.request == *request {
        return Ok(());
    }
    Err(io::Error::other(
        "This handle belongs to a different call. Use a new handle.",
    ))
}
