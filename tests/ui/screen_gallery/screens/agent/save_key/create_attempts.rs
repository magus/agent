use super::isolated_service;
use sha2::{Digest, Sha256};
use std::io;
use std::path::Path;
use std::sync::Arc;
use std::sync::Mutex;

#[derive(Default)]
pub(super) struct Creations {
    attempts: Mutex<Vec<serde_json::Value>>,
}

impl Creations {
    pub(super) fn check(&self, clipboard: std::process::Output) {
        assert!(clipboard.status.success(), "Could not read test clipboard");
        let key = std::str::from_utf8(&clipboard.stdout).unwrap().trim_end();
        assert_eq!(key.len(), 22, "Copy must include the full secret key");

        let verifier = format!("{:x}", Sha256::digest(key.as_bytes()));
        let attempts = self.attempts.lock().unwrap();
        assert_eq!(
            attempts.len(),
            2,
            "Expected only Create workspace and its retry"
        );
        assert_eq!(
            attempts[0], attempts[1],
            "Retry must confirm the same workspace and key"
        );
        assert_eq!(
            attempts[0]["recovery_verifier"], verifier,
            "The saved key must recover the workspace"
        );
    }
}

pub(super) fn start(directory: &Path, endpoint: &Path) -> io::Result<Arc<Creations>> {
    let attempts = Arc::new(Creations::default());
    let creations = Arc::clone(&attempts);

    isolated_service::start(directory, endpoint, move |request| {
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
