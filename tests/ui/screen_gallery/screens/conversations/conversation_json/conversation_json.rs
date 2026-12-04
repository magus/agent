use super::{mac_capture, workspace as fixture};
use std::io;

#[test]
fn empty_event_list() -> io::Result<()> {
    mac_capture(
        "conversations/conversation_json",
        "empty_event_list",
        fixture::fixture(fixture::reply),
        &[
            "menu",
            "Conversation JSON",
            "click",
            "OpenAI events",
            "visible",
            "No OpenAI events were captured. Earlier turns are available under Saved conversation.",
        ],
    )
}

#[test]
fn saved_entries() -> io::Result<()> {
    mac_capture(
        "conversations/conversation_json",
        "saved_entries",
        fixture::fixture(fixture::reply),
        &[
            "menu",
            "Conversation JSON",
            "contains",
            "Where are the notes?",
        ],
    )
}
