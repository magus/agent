use super::{mac_capture, workspace as fixture};
use std::io;

#[test]
fn new_chat_defaults() -> io::Result<()> {
    mac_capture(
        "conversations/conversation_defaults",
        "new_chat_defaults",
        fixture::fixture(fixture::reply),
        &["menu", "Conversation Settings…", "visible", "Save"],
    )
}
