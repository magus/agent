use crate::protocol::{Entry, ServiceRequest};
use crate::service::{desktop_lock::exclusive_desktop, mac::Mac};
use std::io;

#[test]
fn switch_service() -> io::Result<()> {
    let _desktop = exclusive_desktop();
    let mac = Mac::with_reply("First chat reply")?;
    mac.check(&["switch_service", &mac.workspaces.other])
}

#[test]
fn connection_error() -> io::Result<()> {
    let _desktop = exclusive_desktop();
    let mac = Mac::scenario(
        |_| vec![Entry::text("Agent", "Ready")],
        |request| {
            if request.other_workspace && matches!(request.operation, ServiceRequest::List) {
                return Err(io::Error::other("Service fixture is offline"));
            }
            Ok(None)
        },
    )?;
    mac.check(&["connection_error", &mac.workspaces.other])
}
