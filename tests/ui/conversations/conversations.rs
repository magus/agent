use crate::protocol::Entry;
use crate::service::{
    desktop_lock::{exclusive_desktop, shared_desktop},
    mac::Mac,
};
use std::io;

#[test]
fn find() -> io::Result<()> {
    let _desktop = exclusive_desktop();
    let mac = Mac::with_reply("Find example")?;
    mac.check(&["find"])
}

#[test]
fn long_history() -> io::Result<()> {
    let _desktop = shared_desktop();
    let mac = Mac::scenario(
        |_| {
            let mut entries = Vec::new();
            for index in 0..32 {
                entries.push(Entry::text("You", format!("Question {index}")));
                entries.push(Entry::text("Agent", "Example paragraph.\n\n".repeat(8)));
            }
            entries.push(Entry::text("Agent", "Latest fixture reply"));
            entries
        },
        |_| Ok(None),
    )?;
    mac.check(&["long_history"])
}

#[test]
fn simultaneous_conversations() -> io::Result<()> {
    let _desktop = exclusive_desktop();
    let first = Mac::with_reply("First Mac reply")?;
    first.check(&["read", "First Mac reply"])?;

    let second = Mac::with_reply("Second Mac reply")?;
    second.check(&["isolated", "Second Mac reply", "First Mac reply"])?;
    first.check(&["isolated", "First Mac reply", "Second Mac reply"])?;
    second.check(&["isolated", "Second Mac reply", "First Mac reply"])?;
    Ok(())
}
