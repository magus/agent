// Read each flow left to right. Alternatives share a column.
type Column = &'static [(&'static str, &'static str)];
type Flow = (&'static str, &'static str, &'static [Column]);

pub(super) const SECTIONS: &[(&str, &[Flow])] = &[
    (
        "Workspace",
        &[
            (
                "onboarding",
                "Set up a workspace",
                &[
                    &[
                        ("onboarding/first_launch", "First launch on this device."),
                        ("startup/error", "Agent could not start."),
                    ],
                    &[
                        ("workspace/link", "Link an existing workspace."),
                        ("workspace/save_key", "After creating a workspace."),
                    ],
                    &[("workspace/secret_key", "Link using a secret key.")],
                ],
            ),
            (
                "workspace",
                "Request access",
                &[
                    &[
                        ("workspace/invite", "Invite opened on a new device."),
                        (
                            "workspace/already_linked",
                            "Invite opened on an already-linked device.",
                        ),
                    ],
                    &[("workspace/waiting", "Pending · waiting for an admin.")],
                    &[
                        ("workspace/approved", "Approved · the workspace opens."),
                        (
                            "workspace/denied",
                            "Denied · the link form shows the decision.",
                        ),
                    ],
                ],
            ),
            (
                "review-requests",
                "Review a request",
                &[&[(
                    "workspace/admin_review",
                    "On an admin device with a pending request.",
                )]],
            ),
            (
                "linked_devices",
                "Linked devices",
                &[
                    &[
                        ("linked_devices/this_device", "Only Admin device remaining."),
                        (
                            "linked_devices/mixed_access",
                            "Three devices with different access.",
                        ),
                    ],
                    &[(
                        "linked_devices/remove_last_admin",
                        "Removing the last device with Admin access.",
                    )],
                ],
            ),
            (
                "workspace-key",
                "Replace a secret key",
                &[&[("workspace/replace_key", "Before replacing the current key.")]],
            ),
        ],
    ),
    (
        "Conversations",
        &[
            (
                "conversation",
                "Browse conversations",
                &[
                    &[
                        ("conversation/list", "Saved conversations."),
                        ("conversation/search", "No titles match the search."),
                    ],
                    &[
                        ("conversation/saved", "After opening Example chat."),
                        ("conversation/error", "Creating a new conversation failed."),
                    ],
                ],
            ),
            (
                "markdown",
                "Read formatted Markdown",
                &[
                    &[(
                        "markdown/formatting",
                        "Line breaks, inline code, and indentation in a saved reply.",
                    )],
                    &[(
                        "markdown/json_end",
                        "Scroll to the last word of the saved JSON string.",
                    )],
                ],
            ),
            (
                "tool-result",
                "Inspect a tool result",
                &[
                    &[(
                        "conversation/tool_result",
                        "Expanded screen capture in Second chat.",
                    )],
                    &[("conversation/screenshot", "After opening the screenshot.")],
                ],
            ),
            (
                "conversation_settings",
                "Conversation defaults",
                &[&[("conversation_settings/defaults", "Settings for new chats.")]],
            ),
            (
                "conversation_json",
                "Conversation JSON",
                &[
                    &[("conversation_json/saved", "Saved entries in Example chat.")],
                    &[(
                        "conversation_json/empty_events",
                        "OpenAI events selected for a chat with no recorded events.",
                    )],
                ],
            ),
        ],
    ),
    (
        "Devices",
        &[
            (
                "devices",
                "Paired devices",
                &[
                    &[("devices/paired", "One paired Mac.")],
                    &[
                        ("devices/rename", "Editing the paired Mac’s name."),
                        ("devices/revoke", "Before revoking access."),
                        ("devices/manual", "Pairing another device manually."),
                    ],
                ],
            ),
            (
                "desktop_permissions",
                "Desktop permissions",
                &[&[(
                    "desktop_permissions/permissions",
                    "Screen recording and Accessibility on this Mac.",
                )]],
            ),
        ],
    ),
    (
        "ChatGPT",
        &[(
            "chatgpt",
            "Sign out",
            &[
                &[("chatgpt/signed_in", "Workspace signed in.")],
                &[("chatgpt/sign_out_confirmation", "After choosing Sign out.")],
                &[("chatgpt/signed_out", "Workspace signed out.")],
            ],
        )],
    ),
];
