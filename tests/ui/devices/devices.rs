use crate::protocol::Entry;
use crate::service::{
    desktop_lock::{exclusive_desktop, shared_desktop},
    mac::Mac,
};
use std::io;

#[test]
fn rename_peer() -> io::Result<()> {
    let _desktop = exclusive_desktop();
    let mac = Mac::with_reply("Rename example")?;
    mac.check(&["rename_peer"])
}

#[test]
fn permission_button() -> io::Result<()> {
    let _desktop = shared_desktop();
    let mac = Mac::scenario(
        |sender| vec![Entry::text("Desktop permissions", &sender.id)],
        |_| Ok(None),
    )?;
    mac.check(&[
        "press_read",
        "Open Desktop Permissions",
        "Desktop Permissions",
    ])
}
