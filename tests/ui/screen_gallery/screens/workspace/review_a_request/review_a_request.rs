use super::{mac_capture, workspace as fixture};
use std::io;

#[test]
fn pending_request() -> io::Result<()> {
    mac_capture(
        "workspace/review_a_request",
        "pending_request",
        fixture::fixture(fixture::reply),
        &["menu", "Workspace…", "visible", "Approve"],
    )
}
