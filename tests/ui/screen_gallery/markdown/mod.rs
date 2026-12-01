use super::*;
use crate::protocol::{ConversationView, Entry, Target};

pub(super) fn message(_: &Target) -> ConversationView {
    ConversationView {
        entry_list: vec![Entry::text("Agent", include_str!("message.md").trim_end())],
        ..Default::default()
    }
}

#[test]
fn formatting() -> io::Result<()> {
    mac_capture(
        "markdown",
        "formatting",
        workspace::fixture(workspace::reply),
        &["contains", "Packing list"],
    )
}

#[test]
fn json_end() -> io::Result<()> {
    mac_capture(
        "markdown",
        "json_end",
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
