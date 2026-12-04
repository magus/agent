use super::{mac_capture, workspace as fixture};
use std::io;

#[test]
fn manual_pairing() -> io::Result<()> {
    mac_capture(
        "devices/paired_devices",
        "manual_pairing",
        fixture::fixture(fixture::reply),
        &[
            "menu",
            "Devices…",
            "disclose",
            "Pair manually",
            "visible",
            "Request connection",
        ],
    )
}

#[test]
fn paired_mac() -> io::Result<()> {
    mac_capture(
        "devices/paired_devices",
        "paired_mac",
        fixture::fixture(fixture::reply),
        &["menu", "Devices…", "visible", "Rename Office Mac"],
    )
}

#[test]
fn revoke_access() -> io::Result<()> {
    mac_capture(
        "devices/paired_devices",
        "revoke_access",
        fixture::fixture(fixture::reply),
        &[
            "menu",
            "Devices…",
            "click",
            "Options for Office Mac",
            "click",
            "Revoke its access",
            "confirmation",
            "Revoke access for Office Mac?",
        ],
    )
}

#[test]
fn rename_device() -> io::Result<()> {
    mac_capture(
        "devices/paired_devices",
        "rename_device",
        fixture::fixture(fixture::reply),
        &[
            "menu",
            "Devices…",
            "press",
            "Rename Office Mac",
            "visible",
            "Device name",
        ],
    )
}
