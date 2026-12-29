use serde_json::Value;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::Mutex;
use std::time::Duration;

/// Agent's screen control program. It runs apart from Agent, so a crash there loses one action.
/// Agent holds the only connection to it, so no other program can use Agent's permissions.
pub(super) struct DesktopHelper {
    pub executable: PathBuf,
    /// Where it saves screenshots.
    pub output_dir: PathBuf,
    running: Mutex<Option<RunningHelper>>,
}

pub(super) enum HelperError {
    Cancelled,
    /// Nothing was sent.
    NotStarted(io::Error),
    /// The action was sent, and nobody knows whether it happened.
    NoAnswer(io::Error),
}

impl DesktopHelper {
    #[cfg(not(target_os = "ios"))]
    pub fn new(executable: PathBuf, output_dir: PathBuf) -> Self {
        Self {
            executable,
            output_dir,
            running: Mutex::default(),
        }
    }

    /// Sends one action at a time. Starts the helper for the first one and after it stops.
    pub fn send(&self, action: &Value, cancelled: impl Fn() -> bool) -> Result<Value, HelperError> {
        let mut running = self.running.lock().unwrap();
        // Earlier actions may have taken a while.
        if cancelled() {
            return Err(HelperError::Cancelled);
        }
        if running.as_mut().is_some_and(|helper| !helper.is_running()) {
            *running = None;
        }
        let mut helper = match running.take() {
            Some(helper) => helper,
            None => self.start().map_err(HelperError::NotStarted)?,
        };
        // Dropping the helper here stops it, so a late answer cannot reach the next action.
        let answer = helper.exchange(action).map_err(HelperError::NoAnswer)?;
        *running = Some(helper);
        Ok(answer)
    }

    pub(super) fn start(&self) -> io::Result<RunningHelper> {
        // This pair has no path on disk. The helper stops when Agent's end closes.
        let (connection, input) = UnixStream::pair()?;
        connection.set_read_timeout(Some(Duration::from_secs(40)))?;
        connection.set_write_timeout(Some(Duration::from_secs(10)))?;
        let output = input.try_clone()?;
        let process = Command::new(&self.executable)
            .arg(&self.output_dir)
            .arg("--stdio")
            .stdin(OwnedFd::from(input))
            .stdout(OwnedFd::from(output))
            .spawn()?;
        Ok(RunningHelper {
            process,
            connection,
        })
    }
}

pub(super) struct RunningHelper {
    pub(super) process: Child,
    pub(super) connection: UnixStream,
}

impl RunningHelper {
    fn is_running(&mut self) -> bool {
        matches!(self.process.try_wait(), Ok(None))
    }

    pub(super) fn exchange(&mut self, action: &Value) -> io::Result<Value> {
        let mut request = serde_json::to_vec(action)?;
        request.push(b'\n');
        self.connection.write_all(&request)?;
        let mut line = String::new();
        BufReader::new((&self.connection).take(8 * 1024 * 1024)).read_line(&mut line)?;
        if line.is_empty() {
            return Err(io::Error::other("The desktop helper stopped"));
        }
        serde_json::from_str(&line).map_err(io::Error::other)
    }
}

impl Drop for RunningHelper {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
