use super::{mac_capture, workspace as fixture};
use std::io;

#[test]
fn message_draft() -> io::Result<()> {
    mac_capture(
        "conversations/write_a_message",
        "message_draft",
        fixture::fixture(fixture::reply),
        &[
            "visible",
            "Agent can answer, but no devices are set up to run commands.",
            "compose",
            "hello test",
        ],
    )
}
