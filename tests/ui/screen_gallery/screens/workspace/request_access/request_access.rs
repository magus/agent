use super::{mac_capture, workspace as fixture};
use std::io;

#[test]
fn already_linked() -> io::Result<()> {
    mac_capture(
        "workspace/request_access",
        "already_linked",
        fixture::fixture(fixture::reply),
        &[
            "invite",
            fixture::FIRST,
            "visible",
            "This device is already linked.",
        ],
    )
}

#[test]
fn new_invitation() -> io::Result<()> {
    mac_capture(
        "workspace/request_access",
        "new_invitation",
        fixture::fixture(fixture::reply),
        &["invite", fixture::PENDING, "visible", "Request access"],
    )
}

#[test]
fn waiting_for_approval() -> io::Result<()> {
    mac_capture(
        "workspace/request_access",
        "waiting_for_approval",
        fixture::fixture(fixture::reply),
        &[
            "invite",
            fixture::PENDING,
            "press",
            "Request access",
            "visible",
            "Waiting for approval",
        ],
    )
}

#[test]
fn access_approved() -> io::Result<()> {
    mac_capture(
        "workspace/request_access",
        "access_approved",
        fixture::fixture(fixture::reply),
        &[
            "invite",
            fixture::APPROVED,
            "press",
            "Request access",
            "absent",
            "Example chat",
            "visible",
            "No conversations yet",
            "absent",
            "Wrong workspace",
        ],
    )
}

#[test]
fn access_denied() -> io::Result<()> {
    mac_capture(
        "workspace/request_access",
        "access_denied",
        fixture::fixture(fixture::reply),
        &[
            "invite",
            fixture::DENIED,
            "press",
            "Request access",
            "visible",
            "An admin denied this request.",
        ],
    )
}
