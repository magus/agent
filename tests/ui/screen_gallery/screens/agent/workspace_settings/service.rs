use crate::service::screen_gallery::copied_key_verifier::copied_key_verifier;
use crate::service::screen_gallery::{GALLERY_WORKSPACE_ID, isolated_service};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{fs, io, path::Path};

pub(in super::super) fn start(directory: &Path, endpoint: &Path) -> io::Result<()> {
    let enrolled = AtomicBool::new(false);
    let renamed = AtomicBool::new(false);
    let replaced = AtomicBool::new(false);
    isolated_service::serve(directory, endpoint, move |service, sender, request| {
        let action = request["workspace_action"].as_str().unwrap_or_default();
        if action == "memberships" && !enrolled.swap(true, Ordering::Relaxed) {
            let create = json!({
                "workspace_action":"create",
                "workspace_id":GALLERY_WORKSPACE_ID,
                "recovery_verifier":"a".repeat(64)
            });
            service.handle(sender.clone(), create)?;
        }

        // Fail each change once before saving so the same form can retry it.
        if action == "rename" && !renamed.swap(true, Ordering::Relaxed) {
            return Err(io::Error::other("Rename unavailable"));
        }
        if action == "replace_secret_key" && !replaced.swap(true, Ordering::Relaxed) {
            return Err(io::Error::other("Replacement unavailable"));
        }
        service.handle(sender, request)
    })
}

pub(in super::super) fn check(directory: &Path, clipboard: std::process::Output) -> io::Result<()> {
    let verifier = copied_key_verifier(clipboard)?;
    let file = fs::read(directory.join("workspaces.json"))?;
    let registry: Value = serde_json::from_slice(&file)?;
    let workspace = &registry["workspace_by_id"][GALLERY_WORKSPACE_ID];
    if workspace["recovery_verifier"] != verifier {
        return Err(io::Error::other(
            "The copied key must match the replacement on disk",
        ));
    }
    Ok(())
}
