use crate::service::default_workspace_name::default_workspace_name;
use crate::service::screen_gallery::{GALLERY_WORKSPACE_ID, isolated_service};
use sha2::{Digest, Sha256};
use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub(in super::super) struct Creations {
    attempts: Mutex<Vec<serde_json::Value>>,
}

impl Creations {
    pub(in super::super) fn check(&self, clipboard: std::process::Output) -> io::Result<()> {
        if !clipboard.status.success() {
            return Err(io::Error::other("Could not read test clipboard"));
        }

        let text = std::str::from_utf8(&clipboard.stdout).map_err(io::Error::other)?;
        let key = text.trim_end();

        if key.len() != 22 {
            return Err(io::Error::other(format!(
                "Expected 22 bytes in the copied key, got {}",
                key.len()
            )));
        }

        let attempts = self.attempts.lock().unwrap();
        let [first, retry] = attempts.as_slice() else {
            return Err(io::Error::other(format!(
                "Expected Create workspace and its retry, got {} requests",
                attempts.len()
            )));
        };

        if first != retry {
            return Err(io::Error::other(
                "Retry must confirm the same workspace and key",
            ));
        }

        let verifier = format!("{:x}", Sha256::digest(key.as_bytes()));
        if first["recovery_verifier"] != verifier {
            return Err(io::Error::other("The saved key must recover the workspace"));
        }

        Ok(())
    }
}

pub(in super::super) fn start(directory: &Path, endpoint: &Path) -> io::Result<Arc<Creations>> {
    let attempts = Arc::new(Creations::default());
    let creations = Arc::clone(&attempts);

    isolated_service::start(directory, endpoint, move |request, reply| {
        // The creation capture needs a fixed display name across randomly generated workspace IDs.
        if request["workspace_action"] == "memberships"
            && let Some(list) = reply["memberships"].as_array_mut()
        {
            for workspace in list {
                workspace["name"] = default_workspace_name(GALLERY_WORKSPACE_ID).into();
            }
        }

        if request["workspace_action"] == "create" {
            let mut saved = creations.attempts.lock().unwrap();
            saved.push(request);

            // Lose the first reply after the workspace is already on disk.
            if saved.len() == 1 {
                return Err(io::Error::other("Lost create reply"));
            }
        }
        Ok(())
    })?;
    Ok(attempts)
}

#[cfg(test)]
#[path = "service_test.rs"]
mod service_test;
