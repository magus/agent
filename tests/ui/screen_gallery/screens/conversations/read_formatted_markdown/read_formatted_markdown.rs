use super::{mac_capture, workspace};
use crate::protocol::{ConversationView, Entry, Target};
use std::io;

pub(super) fn message(_: &Target) -> ConversationView {
    ConversationView {
        entry_list: vec![Entry::text("Agent", include_str!("message.md").trim_end())],
        ..Default::default()
    }
}

#[test]
fn formatted_reply() -> io::Result<()> {
    mac_capture(
        "conversations/read_formatted_markdown",
        "formatted_reply",
        workspace::fixture(workspace::reply),
        &["contains", "Packing list"],
    )
}

#[test]
fn end_of_json() -> io::Result<()> {
    mac_capture(
        "conversations/read_formatted_markdown",
        "end_of_json",
        workspace::fixture(workspace::reply),
        &[
            "menu",
            "Conversation JSON",
            "contains",
            "COMPASS",
            "scroll right",
            "COMPASS",
        ],
    )
}
