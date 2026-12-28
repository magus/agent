use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io;
use std::path::PathBuf;

const LONGEST_TIMEOUT_MS: u64 = 24 * 60 * 60 * 1000;

/// Work that runs on a Mac.
#[derive(Clone, Deserialize, Serialize)]
#[serde(tag = "tool", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Tool {
    Shell {
        command: String,
        cwd: PathBuf,
        timeout_ms: Option<u64>,
    },
    Computer {
        action: Value,
    },
}

impl Tool {
    pub(crate) fn validate(&self) -> io::Result<()> {
        match self {
            Self::Shell {
                command,
                cwd,
                timeout_ms,
            } => {
                if command.is_empty() || command.len() > 1024 * 1024 {
                    return Err(io::Error::other("Use a command of at most 1 MiB."));
                }
                if !cwd.is_absolute() {
                    return Err(io::Error::other("Use an absolute path for cwd."));
                }
                if timeout_ms.is_some_and(|limit| !(1..=LONGEST_TIMEOUT_MS).contains(&limit)) {
                    return Err(io::Error::other(
                        "Use a timeout_ms from 1 to 86400000, which is 24 hours.",
                    ));
                }
            }
            Self::Computer { action } => {
                if serde_json::to_vec(action)?.len() > 8 * 1024 * 1024 {
                    return Err(io::Error::other("Use an action of at most 8 MiB."));
                }
            }
        }
        Ok(())
    }
}
