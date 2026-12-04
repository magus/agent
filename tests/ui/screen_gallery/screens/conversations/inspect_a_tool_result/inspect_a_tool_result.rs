use super::{mac_capture, workspace as fixture};
use std::io;

#[test]
fn expanded_tool_result() -> io::Result<()> {
    mac_capture(
        "conversations/inspect_a_tool_result",
        "expanded_tool_result",
        fixture::fixture(fixture::reply),
        &[
            "select",
            "Second chat",
            "visible",
            "Where should I save it?",
            "click",
            "Capture, Mac mini, completed",
            "visible",
            "Open screenshot",
        ],
    )
}

#[test]
fn screenshot_preview() -> io::Result<()> {
    mac_capture(
        "conversations/inspect_a_tool_result",
        "screenshot_preview",
        fixture::fixture(fixture::reply),
        &[
            "select",
            "Second chat",
            "click",
            "Capture, Mac mini, completed",
            "press",
            "Open screenshot",
            "visible",
            "Done",
        ],
    )
}
