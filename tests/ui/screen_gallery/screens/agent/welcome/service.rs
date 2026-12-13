use crate::service::screen_gallery::isolated_service;
use std::sync::atomic::{AtomicBool, Ordering};
use std::{io, path::Path};

pub(in super::super) fn start(directory: &Path, endpoint: &Path) -> io::Result<()> {
    let first_membership = AtomicBool::new(true);
    isolated_service::start(directory, endpoint, move |request, _| {
        if request["workspace_action"] == "memberships"
            && first_membership.swap(false, Ordering::SeqCst)
        {
            return Err(io::Error::other("Service starting"));
        }
        Ok(())
    })
}
