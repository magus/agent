// Read each flow left to right. The first state is primary. Alternatives follow it in the same column.
type Column = &'static [(&'static str, &'static str, &'static str)];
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
                        ("onboarding/first_launch", "First launch", ""),
                        ("startup/error", "Startup error", "The app could not start."),
                    ],
                    &[
                        ("workspace/link", "Link workspace", ""),
                        (
                            "workspace/save_key",
                            "Save secret key",
                            "Shown after creating a workspace.",
                        ),
                    ],
                    &[("workspace/secret_key", "Use secret key", "")],
                ],
            ),
            (
                "workspace",
                "Request access",
                &[
                    &[
                        ("workspace/invite", "New invitation", ""),
                        ("workspace/already_linked", "Already linked", ""),
                    ],
                    &[("workspace/waiting", "Waiting for approval", "")],
                    &[
                        (
                            "workspace/approved",
                            "Access approved",
                            "The workspace opens after approval.",
                        ),
                        (
                            "workspace/denied",
                            "Access denied",
                            "The link form shows the decision.",
                        ),
                    ],
                ],
            ),
            (
                "review-requests",
                "Review a request",
                &[&[(
                    "workspace/admin_review",
                    "Pending request",
                    "An admin reviews a device request.",
                )]],
            ),
            (
                "linked_devices",
                "Linked devices",
                &[
                    &[
                        ("linked_devices/this_device", "Last admin", ""),
                        (
                            "linked_devices/mixed_access",
                            "Device access",
                            "Three devices with different access.",
                        ),
                    ],
                    &[("linked_devices/remove_last_admin", "Remove last admin", "")],
                ],
            ),
            (
                "workspace-key",
                "Replace a secret key",
                &[&[("workspace/replace_key", "Replace secret key", "")]],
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
                        ("conversation/list", "Chat list", ""),
                        (
                            "conversation/search",
                            "Empty search",
                            "No chat titles match the search.",
                        ),
                    ],
                    &[
                        ("conversation/saved", "Saved chat", ""),
                        ("conversation/error", "Chat creation failed", ""),
                    ],
                ],
            ),
            (
                "composer",
                "Write a message",
                &[&[(
                    "composer/draft",
                    "Message draft",
                    "Send is available with no command devices.",
                )]],
            ),
            (
                "markdown",
                "Read formatted Markdown",
                &[
                    &[(
                        "markdown/formatting",
                        "Formatted reply",
                        "Line breaks, inline code and indentation.",
                    )],
                    &[(
                        "markdown/json_end",
                        "End of JSON",
                        "Scrolled to the last word of the JSON string.",
                    )],
                ],
            ),
            (
                "tool-result",
                "Inspect a tool result",
                &[
                    &[("conversation/tool_result", "Expanded tool result", "")],
                    &[("conversation/screenshot", "Screenshot preview", "")],
                ],
            ),
            (
                "conversation_settings",
                "Conversation defaults",
                &[&[("conversation_settings/defaults", "New chat defaults", "")]],
            ),
            (
                "conversation_json",
                "Conversation JSON",
                &[
                    &[("conversation_json/saved", "Saved entries", "")],
                    &[(
                        "conversation_json/empty_events",
                        "Empty event list",
                        "The chat has no recorded OpenAI events.",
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
                    &[("devices/paired", "Paired Mac", "")],
                    &[
                        ("devices/rename", "Rename device", ""),
                        ("devices/revoke", "Revoke access", ""),
                        ("devices/manual", "Manual pairing", ""),
                    ],
                ],
            ),
            (
                "desktop_permissions",
                "Desktop permissions",
                &[&[(
                    "desktop_permissions/permissions",
                    "Computer use permissions",
                    "Screen Recording and Accessibility on Mac.",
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
                &[("chatgpt/signed_in", "Signed in", "")],
                &[("chatgpt/sign_out_confirmation", "Confirm sign out", "")],
                &[("chatgpt/signed_out", "Signed out", "")],
            ],
        )],
    ),
];
