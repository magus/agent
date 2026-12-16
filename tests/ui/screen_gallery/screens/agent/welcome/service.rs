use crate::service::screen_gallery::isolated_service;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{io, path::Path};

pub(in super::super) fn start(directory: &Path, endpoint: &Path) -> io::Result<()> {
    // Fail startup and the first button press. The next press should recover.
    let lookup_count = AtomicUsize::new(0);
    isolated_service::start(directory, endpoint, move |request, _| {
        if request["workspace_action"] == "memberships"
            && lookup_count.fetch_add(1, Ordering::SeqCst) < 2
        {
            return Err(io::Error::other("Service starting"));
        }
        Ok(())
    })
}
