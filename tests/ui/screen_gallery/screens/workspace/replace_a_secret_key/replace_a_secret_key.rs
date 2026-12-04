use super::{mac_capture, workspace as fixture};
use std::io;

#[test]
fn replace_secret_key() -> io::Result<()> {
    mac_capture(
        "workspace/replace_a_secret_key",
        "replace_secret_key",
        fixture::fixture(fixture::reply),
        &[
            "menu",
            "Workspace…",
            "press",
            "Replace secret key",
            "visible",
            "The old key will stop working. Linked devices keep their access.",
        ],
    )
}
