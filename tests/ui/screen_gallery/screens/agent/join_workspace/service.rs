use crate::service::screen_gallery::{isolated_service, workspace_file::save_workspace};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{fs, io, path::Path};

pub(in super::super) fn start(directory: &Path, endpoint: &Path) -> io::Result<()> {
    let home = directory.join("join");
    fs::create_dir(&home)?;
    let workspace = serde_json::from_slice(include_bytes!("workspace.json"))?;
    save_workspace(&home, "00000000-0000-4000-8000-000000000010", workspace)?;
    let first_tool_preview = AtomicBool::new(true);
    let first_key_preview = AtomicBool::new(true);
    let first_request = AtomicBool::new(true);
    let first_link = AtomicBool::new(true);
    isolated_service::start(&home, endpoint, move |request, _| {
        let tool_preview = request["workspace_action"] == "preview_invite"
            && request["invite_id"] == "00000000-0000-4000-8000-000000000002";
        if tool_preview && first_tool_preview.swap(false, Ordering::Relaxed) {
            return Err(io::Error::other("Lost preview reply"));
        }
        if request["workspace_action"] == "preview_recovery"
            && first_key_preview.swap(false, Ordering::Relaxed)
        {
            return Err(io::Error::other("Lost secret key preview reply"));
        }
        if request["workspace_action"] == "begin_link"
            && first_request.swap(false, Ordering::Relaxed)
        {
            return Err(io::Error::other("Lost enrollment reply"));
        }
        if request["workspace_action"] == "link_with_key"
            && first_link.swap(false, Ordering::Relaxed)
        {
            return Err(io::Error::other("Lost device link reply"));
        }
        Ok(())
    })
}
