type Column = &'static [(&'static str, &'static str, &'static str)];
type Flow = (&'static str, &'static str, &'static [Column]);

const WELCOME: Column = &[
    ("agent/welcome/initial", "Welcome", ""),
    ("agent/welcome/startup_error", "Service unavailable", ""),
];
const SECRET_KEY: Column = &[
    ("agent/secret_key/initial", "Before saved key", ""),
    ("agent/secret_key/ready", "After saved key", ""),
    ("agent/secret_key/created", "Create workspace success", ""),
    ("agent/secret_key/failed", "Create workspace failed", ""),
];
const STATIC_INVITE: &str = "agent/join_workspace/initial_static";
const JOIN_WORKSPACE: &[Column] = &[
    &[
        ("agent/join_workspace/initial", "Invite link input", ""),
        (STATIC_INVITE, "Invite link with static icon", ""),
        ("agent/join_workspace/key_input", "Secret key input", ""),
        (
            "agent/join_workspace/unavailable",
            "Invite lookup failed",
            "",
        ),
    ],
    &[
        (
            "agent/join_workspace/invite_partial",
            "Partial invite link",
            "",
        ),
        ("agent/join_workspace/key_partial", "Partial secret key", ""),
        (
            "agent/join_workspace/key_unavailable",
            "Secret key lookup failed",
            "",
        ),
    ],
    &[
        ("agent/join_workspace/invite", "Invite workspace", ""),
        ("agent/join_workspace/key", "Secret key workspace", ""),
    ],
    &[
        ("agent/join_workspace/failed", "Request access failed", ""),
        ("agent/join_workspace/key_failed", "Link device failed", ""),
    ],
];

const WORKSPACE: Column = &[
    ("agent/workspace/workspace_role_admin", "Admin", ""),
    ("agent/workspace/workspace_role_tool", "Tool only", ""),
    ("agent/workspace/workspace_role_none", "Neither role", ""),
];

const WORKSPACES: &[Column] = &[
    &[
        ("agent/workspaces/picker", "Switch workspace", ""),
        ("agent/workspaces/pending", "Pending request", ""),
    ],
    &[
        ("agent/workspaces/add", "Add workspace", ""),
        ("agent/workspaces/approved", "Approved requests", ""),
    ],
];

const WORKSPACE_SETTINGS: &[Column] = &[
    &[
        ("agent/workspace_settings/initial", "Settings", ""),
        (
            "agent/workspace_settings/key_initial",
            "Before saved key",
            "",
        ),
    ],
    &[
        ("agent/workspace_settings/editing", "Editing name", ""),
        ("agent/workspace_settings/key_ready", "After saved key", ""),
    ],
    &[
        (
            "agent/workspace_settings/rename_failed",
            "Rename failed",
            "",
        ),
        (
            "agent/workspace_settings/key_failed",
            "Replace key failed",
            "",
        ),
    ],
];

const DEVICES: &[Column] = &[
    &[
        ("agent/devices/initial", "Devices", ""),
        ("agent/devices/editing", "Edit device", ""),
        ("agent/devices/remove_admin", "Remove Admin", ""),
        ("agent/devices/last_admin", "Last Admin", ""),
        ("agent/devices/invite", "Invite with Tool", ""),
        ("agent/devices/approve_failed", "Approval failed", ""),
    ],
    &[
        ("agent/devices/incoming", "Incoming request", ""),
        ("agent/devices/name_taken", "Name already in use", ""),
        ("agent/devices/remove_tool", "Remove Tool", ""),
        ("agent/devices/verify", "Verify secret key", ""),
        ("agent/devices/invite_admin", "Invite with Admin", ""),
        ("agent/devices/deny_failed", "Denial failed", ""),
    ],
    &[
        ("agent/devices/empty", "No devices", ""),
        ("agent/devices/save_failed", "Save changes failed", ""),
        ("agent/devices/remove_both", "Remove both roles", ""),
        ("agent/devices/key_mismatch", "Incorrect secret key", ""),
        ("agent/devices/invite_failed", "Invite change failed", ""),
    ],
    &[
        ("agent/devices/load_failed", "Load devices failed", ""),
        ("agent/devices/changed", "Edited by another Admin", ""),
    ],
];

pub(super) const MAC_ONLY: &[&str] = &["settings"];
pub(super) const IPHONE_ONLY: &[&str] = &[STATIC_INVITE];

const SETTINGS: &[Column] = &[
    &[("agent/settings/initial", "Open at login off", "")],
    &[("agent/settings/open_at_login", "Open at login on", "")],
];

const TOAST: Column = &[
    ("agent/toast/styles", "Styles", ""),
    ("agent/toast/widths", "Message widths", ""),
];

pub(super) const SECTIONS: &[(&str, &[Flow])] = &[
    (
        "Agent",
        &[
            ("welcome", "Welcome", &[WELCOME]),
            ("secret_key", "Secret key", &[SECRET_KEY]),
            ("join_workspace", "Join workspace", JOIN_WORKSPACE),
            ("settings", "Settings", SETTINGS),
            ("toast", "Toast", &[TOAST]),
        ],
    ),
    (
        "Workspace",
        &[
            ("workspace", "Workspace", &[WORKSPACE]),
            ("workspaces", "Workspaces", WORKSPACES),
            ("devices", "Devices", DEVICES),
            ("workspace_settings", "Settings", WORKSPACE_SETTINGS),
        ],
    ),
];

pub(super) fn capture_paths(platform: &str) -> impl Iterator<Item = &'static str> {
    let mac = platform == "macos";
    SECTIONS
        .iter()
        .flat_map(|(_, flows)| flows.iter())
        .filter(move |(name, _, _)| mac || !MAC_ONLY.contains(name))
        .flat_map(|(_, _, columns)| columns.iter())
        .flat_map(|column| column.iter())
        .map(|(path, _, _)| *path)
        .filter(move |path| !mac || !IPHONE_ONLY.contains(path))
}
