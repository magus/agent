use super::{mac_capture, workspace as fixture};
use std::io;

#[test]
fn signed_in() -> io::Result<()> {
    mac_capture(
        "chatgpt/sign_out",
        "signed_in",
        fixture::fixture(fixture::reply),
        &[
            "menu",
            "Workspace…",
            "press",
            "Workspace ba96300a",
            "visible",
            "Second chat reply",
            "menu",
            "ChatGPT Account…",
            "visible",
            "studio@example.test",
        ],
    )
}

#[test]
fn confirm_sign_out() -> io::Result<()> {
    mac_capture(
        "chatgpt/sign_out",
        "confirm_sign_out",
        fixture::fixture(fixture::reply),
        &[
            "menu",
            "Workspace…",
            "press",
            "Workspace ba96300a",
            "visible",
            "Second chat reply",
            "menu",
            "ChatGPT Account…",
            "press",
            "Sign out",
            "confirmation",
            "Sign this workspace out of ChatGPT?",
        ],
    )
}

#[test]
fn signed_out() -> io::Result<()> {
    mac_capture(
        "chatgpt/sign_out",
        "signed_out",
        fixture::fixture(fixture::reply),
        &[
            "menu",
            "ChatGPT Account…",
            "visible",
            "Continue with ChatGPT",
        ],
    )
}
