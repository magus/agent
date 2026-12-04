use super::{mac_capture, workspace as fixture};
use std::io;

#[test]
fn link_workspace() -> io::Result<()> {
    mac_capture(
        "workspace/set_up_a_workspace",
        "link_workspace",
        fixture::fixture(fixture::reply),
        &[
            "menu",
            "Workspace…",
            "press",
            "Link workspace",
            "visible",
            "Request access",
        ],
    )
}

#[test]
fn use_secret_key() -> io::Result<()> {
    mac_capture(
        "workspace/set_up_a_workspace",
        "use_secret_key",
        fixture::fixture(fixture::reply),
        &[
            "menu",
            "Workspace…",
            "press",
            "Link workspace",
            "press",
            "Use a secret key",
            "visible",
            "Link device",
        ],
    )
}

#[test]
fn save_secret_key() -> io::Result<()> {
    mac_capture(
        "workspace/set_up_a_workspace",
        "save_secret_key",
        fixture::fixture(fixture::reply),
        &[
            "menu",
            "Workspace…",
            "press",
            "Create workspace",
            "visible",
            "I saved my key",
        ],
    )
}

#[test]
fn first_launch() -> io::Result<()> {
    mac_capture(
        "workspace/set_up_a_workspace",
        "first_launch",
        fixture::fixture(fixture::fresh),
        &[],
    )
}

#[test]
fn startup_error() -> io::Result<()> {
    mac_capture(
        "workspace/set_up_a_workspace",
        "startup_error",
        fixture::fixture(fixture::fresh),
        &[],
    )
}
