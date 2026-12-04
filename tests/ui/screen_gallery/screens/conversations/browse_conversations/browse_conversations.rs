use super::{mac_capture, workspace as fixture};
use std::io;

#[test]
fn chat_creation_failed() -> io::Result<()> {
    mac_capture(
        "conversations/browse_conversations",
        "chat_creation_failed",
        fixture::fixture(fixture::reply),
        &[
            "menu",
            "New Conversation",
            "visible",
            "Couldn’t create the conversation.",
        ],
    )
}

#[test]
fn saved_chat() -> io::Result<()> {
    mac_capture(
        "conversations/browse_conversations",
        "saved_chat",
        fixture::fixture(fixture::reply),
        &["visible", "The notes are ready."],
    )
}

#[test]
fn empty_search() -> io::Result<()> {
    mac_capture(
        "conversations/browse_conversations",
        "empty_search",
        fixture::fixture(fixture::reply),
        &[
            "search",
            "No matching title",
            "contains",
            "Check the spelling",
        ],
    )
}
