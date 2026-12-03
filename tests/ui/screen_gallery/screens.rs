use super::{mac_capture, workspace as fixture};
use std::io;

macro_rules! screen {
    ($screen:ident { $($state:ident => [$($step:expr),*]),+ $(,)? }) => {
        mod $screen {
            use super::*;
            $(
                #[test]
                fn $state() -> io::Result<()> {
                    mac_capture(stringify!($screen), stringify!($state), fixture::fixture(fixture::reply), &[$($step),*])
                }
            )+
        }
    };
}

screen!(conversation {
    error => ["menu", "New Conversation", "visible", "Couldn’t create the conversation."],
    saved => ["visible", "The notes are ready."],
    tool_result => ["select", "Second chat", "visible", "Where should I save it?", "click", "Capture, Mac mini, completed", "visible", "Open screenshot"],
    screenshot => ["select", "Second chat", "click", "Capture, Mac mini, completed", "press", "Open screenshot", "visible", "Done"],
    search => ["search", "No matching title", "contains", "Check the spelling"],
});

screen!(composer {
    draft => ["visible", "Agent can answer, but no devices are set up to run commands.", "compose", "hello test"],
});

screen!(workspace {
    admin_review => ["menu", "Workspace…", "visible", "Approve"],
    replace_key => ["menu", "Workspace…", "press", "Replace secret key", "visible", "The old key will stop working. Linked devices keep their access."],
    link => ["menu", "Workspace…", "press", "Link workspace", "visible", "Request access"],
    secret_key => ["menu", "Workspace…", "press", "Link workspace", "press", "Use a secret key", "visible", "Link device"],
    already_linked => ["invite", fixture::FIRST, "visible", "This device is already linked."],
    invite => ["invite", fixture::PENDING, "visible", "Request access"],
    waiting => ["invite", fixture::PENDING, "press", "Request access", "visible", "Waiting for approval"],
    approved => ["invite", fixture::APPROVED, "press", "Request access", "absent", "Example chat", "visible", "No conversations yet", "absent", "Wrong workspace"],
    save_key => ["menu", "Workspace…", "press", "Create workspace", "visible", "I saved my key"],
    denied => ["invite", fixture::DENIED, "press", "Request access", "visible", "An admin denied this request."],
});

screen!(conversation_settings {
    defaults => ["menu", "Conversation Settings…", "visible", "Save"],
});

screen!(devices {
    manual => ["menu", "Devices…", "disclose", "Pair manually", "visible", "Request connection"],
    paired => ["menu", "Devices…", "visible", "Rename Office Mac"],
    revoke => ["menu", "Devices…", "click", "Options for Office Mac", "click", "Revoke its access", "confirmation", "Revoke access for Office Mac?"],
    rename => ["menu", "Devices…", "press", "Rename Office Mac", "visible", "Device name"],
});

screen!(chatgpt {
    signed_in => ["menu", "Workspace…", "press", "Workspace ba96300a", "visible", "Second chat reply", "menu", "ChatGPT Account…", "visible", "studio@example.test"],
    sign_out_confirmation => ["menu", "Workspace…", "press", "Workspace ba96300a", "visible", "Second chat reply", "menu", "ChatGPT Account…", "press", "Sign out", "confirmation", "Sign this workspace out of ChatGPT?"],
    signed_out => ["menu", "ChatGPT Account…", "visible", "Continue with ChatGPT"],
});

screen!(conversation_json {
    empty_events => ["menu", "Conversation JSON", "click", "OpenAI events", "visible", "No OpenAI events were captured. Earlier turns are available under Saved conversation."],
    saved => ["menu", "Conversation JSON", "contains", "Where are the notes?"],
});

screen!(desktop_permissions {
    permissions => ["menu", "Desktop Permissions…", "visible", "Check capture"],
});

#[test]
fn onboarding() -> io::Result<()> {
    mac_capture(
        "onboarding",
        "first_launch",
        fixture::fixture(fixture::fresh),
        &[],
    )
}

#[test]
fn startup() -> io::Result<()> {
    mac_capture("startup", "error", fixture::fixture(fixture::fresh), &[])
}
