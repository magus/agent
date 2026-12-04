use super::{mac_capture, workspace as fixture};
use std::io;

#[test]
fn computer_use_permissions() -> io::Result<()> {
    mac_capture(
        "devices/desktop_permissions",
        "computer_use_permissions",
        fixture::fixture(fixture::reply),
        &["menu", "Desktop Permissions…", "visible", "Check capture"],
    )
}
