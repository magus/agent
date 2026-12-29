use super::call_store::SavedCall;
use super::tool_reply::{ToolReply, ToolStatus};
use crate::devices::device_store::save_json;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{fs, io, thread};

const KEPT_FOR: Duration = Duration::from_secs(24 * 60 * 60);
const CHECK_INTERVAL: Duration = Duration::from_secs(60 * 60);

/// Deletes old results now and every hour, in every folder of saved calls.
pub(crate) fn keep_deleting_old_results(
    folder_list: impl Fn() -> io::Result<Vec<PathBuf>> + Send + 'static,
) -> io::Result<()> {
    thread::Builder::new()
        .name("old-results".into())
        .spawn(move || {
            loop {
                match folder_list() {
                    // One unreadable folder must not keep the results in the others.
                    Ok(folders) => folders.iter().for_each(|folder| {
                        delete_old_results(folder).unwrap_or_else(report);
                    }),
                    Err(error) => report(error),
                }
                thread::sleep(CHECK_INTERVAL);
            }
        })?;
    Ok(())
}

/// A day after a call ends, only a small record stays, so repeating the call still runs nothing.
pub(crate) fn delete_old_results(folder: &Path) -> io::Result<()> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for entry in entries {
        delete_if_old(&entry?.path()).unwrap_or_else(report);
    }
    Ok(())
}

fn report(error: io::Error) {
    eprintln!("Could not delete an old tool result: {error}");
}

fn delete_if_old(path: &Path) -> io::Result<()> {
    // Each file is saved for the last time when its call ends.
    let saved = fs::metadata(path)?.modified()?;
    if SystemTime::now().duration_since(saved).unwrap_or_default() < KEPT_FOR {
        return Ok(());
    }
    match path.extension().and_then(|extension| extension.to_str()) {
        // A crash can leave a temporary file with part of a result.
        Some("jpg" | "tmp") => fs::remove_file(path),
        Some("json") => {
            let call: SavedCall = serde_json::from_slice(&fs::read(path)?)?;
            if call.is_expired() || call.reply.status == ToolStatus::Running {
                return Ok(());
            }
            let error = "This call ended more than a day ago, so its result was deleted. \
                         It did not run again. Use a new handle to run something.";
            let record = SavedCall {
                request: Value::Null,
                reply: ToolReply::without_output(call.reply.status, error),
            };
            save_json(path, &record)
        }
        _ => Ok(()),
    }
}
