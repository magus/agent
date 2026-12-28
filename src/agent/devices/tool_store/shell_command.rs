use super::output_tail::OutputTail;
use crate::devices::tool_call::{RunningCall, ToolReply, ToolStatus};
use serde_json::{Value, json};
use std::io::Read;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// How long to read output after the shell ends.
const LAST_OUTPUT_WAIT: Duration = Duration::from_secs(1);

pub(super) fn run_shell(
    command: &str,
    cwd: &Path,
    timeout: Option<Duration>,
    call: &RunningCall,
) -> ToolReply {
    let spawned = Command::new("/bin/zsh")
        .arg("-lc")
        .arg(command)
        .current_dir(cwd)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(error) => {
            return ToolReply::failed(format!(
                "Could not start the command in {}: {error}",
                cwd.display()
            ));
        }
    };
    let (stdout, stdout_reader) = keep_tail(child.stdout.take().unwrap());
    let (stderr, stderr_reader) = keep_tail(child.stderr.take().unwrap());
    let output = move |exit: Option<ExitStatus>| shell_output(exit, &stdout, &stderr);
    call.show_output({
        let output = output.clone();
        move || output(None)
    });

    let started = Instant::now();
    let mut status = ToolStatus::Completed;
    let exit = loop {
        match child.try_wait() {
            Ok(Some(exit)) => break Ok(exit),
            Ok(None) => {}
            Err(error) => break Err(error),
        }
        if call.cancelled() {
            status = ToolStatus::Cancelled;
        } else if timeout.is_some_and(|limit| started.elapsed() >= limit) {
            status = ToolStatus::TimedOut;
        }
        if status != ToolStatus::Completed {
            stop_group(child.id());
            break child.wait();
        }
        thread::sleep(Duration::from_millis(10));
    };
    // Stop background children, then read what is left. A child that left the group can keep the
    // output open for as long as it runs, so do not wait for that.
    stop_group(child.id());
    let ended = Instant::now();
    while !(stdout_reader.is_finished() && stderr_reader.is_finished())
        && ended.elapsed() < LAST_OUTPUT_WAIT
    {
        thread::sleep(Duration::from_millis(1));
    }
    match exit {
        Ok(exit) => ToolReply {
            status,
            output: output(Some(exit)),
            error: None,
        },
        Err(error) => ToolReply {
            status: ToolStatus::Interrupted,
            output: output(None),
            error: Some(format!("Could not read how the command ended: {error}")),
        },
    }
}

/// The shell leads its own process group, so this also stops what it started.
fn stop_group(shell: u32) {
    unsafe {
        libc::kill(-(shell as i32), libc::SIGKILL);
    }
}

type SharedTail = Arc<Mutex<OutputTail>>;

fn keep_tail(mut stream: impl Read + Send + 'static) -> (SharedTail, JoinHandle<()>) {
    let tail = SharedTail::default();
    let shared = tail.clone();
    let reader = thread::spawn(move || {
        let mut buffer = [0; 8192];
        while let Ok(count @ 1..) = stream.read(&mut buffer) {
            shared.lock().unwrap().push(&buffer[..count]);
        }
    });
    (tail, reader)
}

fn shell_output(exit: Option<ExitStatus>, stdout: &SharedTail, stderr: &SharedTail) -> Value {
    let (stdout, stdout_dropped) = stdout.lock().unwrap().text();
    let (stderr, stderr_dropped) = stderr.lock().unwrap().text();
    // Report a signal the way a shell does.
    let exit_code = exit.and_then(|exit| exit.code().or(exit.signal().map(|signal| 128 + signal)));
    json!({
        "exit_code": exit_code,
        "stdout": stdout,
        "stderr": stderr,
        "truncated": stdout_dropped || stderr_dropped
    })
}
