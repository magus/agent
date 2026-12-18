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
const JOIN_WORKSPACE: &[Column] = &[
    &[
        ("agent/join_workspace/initial", "Invite link input", ""),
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

const TOAST: Column = &[
    ("agent/toast/styles", "Styles", ""),
    ("agent/toast/widths", "Message widths", ""),
];

pub(super) const SECTIONS: &[(&str, &[Flow])] = &[(
    "Agent",
    &[
        ("welcome", "Welcome", &[WELCOME]),
        ("secret_key", "Secret key", &[SECRET_KEY]),
        ("join_workspace", "Join workspace", JOIN_WORKSPACE),
        ("workspace", "Workspace", &[WORKSPACE]),
        ("workspaces", "Workspaces", WORKSPACES),
        ("toast", "Toast", &[TOAST]),
    ],
)];

pub(super) fn capture_paths() -> impl Iterator<Item = &'static str> {
    SECTIONS
        .iter()
        .flat_map(|(_, flows)| flows.iter())
        .flat_map(|(_, _, columns)| columns.iter())
        .flat_map(|column| column.iter())
        .map(|(path, _, _)| *path)
}
