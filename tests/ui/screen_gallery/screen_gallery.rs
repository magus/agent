use super::{desktop_lock, mac, mock_workspace_service};
use compare::compare;
use mac_capture::mac_capture;

#[path = "screens/conversations/browse_conversations/browse_conversations.rs"]
mod browse_conversations;
#[path = "core/compare/compare.rs"]
mod compare;
#[path = "core/capture/conversation.rs"]
mod conversation;
#[path = "screens/conversations/conversation_defaults/conversation_defaults.rs"]
mod conversation_defaults;
#[path = "screens/conversations/conversation_json/conversation_json.rs"]
mod conversation_json;
#[path = "screens/devices/desktop_permissions/desktop_permissions.rs"]
mod desktop_permissions;
#[path = "viewer/gallery_index.rs"]
mod gallery_index;
#[path = "screens/conversations/inspect_a_tool_result/inspect_a_tool_result.rs"]
mod inspect_a_tool_result;
#[path = "core/capture/iphone.rs"]
mod iphone;
#[path = "screens/workspace/linked_devices/linked_devices.rs"]
mod linked_devices;
#[path = "core/capture/mac_capture.rs"]
mod mac_capture;
#[path = "screens/devices/paired_devices/paired_devices.rs"]
mod paired_devices;
#[path = "screens/conversations/read_formatted_markdown/read_formatted_markdown.rs"]
mod read_formatted_markdown;
#[path = "screens/workspace/replace_a_secret_key/replace_a_secret_key.rs"]
mod replace_a_secret_key;
#[path = "screens/workspace/request_access/request_access.rs"]
mod request_access;
#[path = "screens/workspace/review_a_request/review_a_request.rs"]
mod review_a_request;
#[path = "screens/workspace/set_up_a_workspace/set_up_a_workspace.rs"]
mod set_up_a_workspace;
#[path = "screens/chatgpt/sign_out/sign_out.rs"]
mod sign_out;
#[path = "core/capture/workspace.rs"]
mod workspace;
#[path = "screens/conversations/write_a_message/write_a_message.rs"]
mod write_a_message;

// Read each flow left to right. The first state is primary. Alternatives follow it in the same column.
type Column = &'static [(&'static str, &'static str, &'static str)];
type Flow = (&'static str, &'static str, &'static [Column]);

const SECTIONS: &[(&str, &[Flow])] = &[
    (
        "Workspace",
        &[
            (
                "set_up_a_workspace",
                "Set up a workspace",
                &[
                    &[
                        (
                            "workspace/set_up_a_workspace/first_launch",
                            "First launch",
                            "",
                        ),
                        (
                            "workspace/set_up_a_workspace/startup_error",
                            "Startup error",
                            "The app could not start.",
                        ),
                    ],
                    &[
                        (
                            "workspace/set_up_a_workspace/link_workspace",
                            "Link workspace",
                            "",
                        ),
                        (
                            "workspace/set_up_a_workspace/save_secret_key",
                            "Save secret key",
                            "Shown after creating a workspace.",
                        ),
                    ],
                    &[(
                        "workspace/set_up_a_workspace/use_secret_key",
                        "Use secret key",
                        "",
                    )],
                ],
            ),
            (
                "request_access",
                "Request access",
                &[
                    &[
                        (
                            "workspace/request_access/new_invitation",
                            "New invitation",
                            "",
                        ),
                        (
                            "workspace/request_access/already_linked",
                            "Already linked",
                            "",
                        ),
                    ],
                    &[(
                        "workspace/request_access/waiting_for_approval",
                        "Waiting for approval",
                        "",
                    )],
                    &[
                        (
                            "workspace/request_access/access_approved",
                            "Access approved",
                            "The workspace opens after approval.",
                        ),
                        (
                            "workspace/request_access/access_denied",
                            "Access denied",
                            "The link form shows the decision.",
                        ),
                    ],
                ],
            ),
            (
                "review_a_request",
                "Review a request",
                &[&[(
                    "workspace/review_a_request/pending_request",
                    "Pending request",
                    "An admin reviews a device request.",
                )]],
            ),
            (
                "linked_devices",
                "Linked devices",
                &[
                    &[
                        ("workspace/linked_devices/last_admin", "Last admin", ""),
                        (
                            "workspace/linked_devices/device_access",
                            "Device access",
                            "Three devices with different access.",
                        ),
                    ],
                    &[(
                        "workspace/linked_devices/remove_last_admin",
                        "Remove last admin",
                        "",
                    )],
                ],
            ),
            (
                "replace_a_secret_key",
                "Replace a secret key",
                &[&[(
                    "workspace/replace_a_secret_key/replace_secret_key",
                    "Replace secret key",
                    "",
                )]],
            ),
        ],
    ),
    (
        "Conversations",
        &[
            (
                "browse_conversations",
                "Browse conversations",
                &[
                    &[
                        (
                            "conversations/browse_conversations/chat_list",
                            "Chat list",
                            "",
                        ),
                        (
                            "conversations/browse_conversations/empty_search",
                            "Empty search",
                            "No chat titles match the search.",
                        ),
                    ],
                    &[
                        (
                            "conversations/browse_conversations/saved_chat",
                            "Saved chat",
                            "",
                        ),
                        (
                            "conversations/browse_conversations/chat_creation_failed",
                            "Chat creation failed",
                            "",
                        ),
                    ],
                ],
            ),
            (
                "write_a_message",
                "Write a message",
                &[&[(
                    "conversations/write_a_message/message_draft",
                    "Message draft",
                    "Send is available with no command devices.",
                )]],
            ),
            (
                "read_formatted_markdown",
                "Read formatted Markdown",
                &[
                    &[(
                        "conversations/read_formatted_markdown/formatted_reply",
                        "Formatted reply",
                        "Line breaks, inline code and indentation.",
                    )],
                    &[(
                        "conversations/read_formatted_markdown/end_of_json",
                        "End of JSON",
                        "Scrolled to the last word of the JSON string.",
                    )],
                ],
            ),
            (
                "inspect_a_tool_result",
                "Inspect a tool result",
                &[
                    &[(
                        "conversations/inspect_a_tool_result/expanded_tool_result",
                        "Expanded tool result",
                        "",
                    )],
                    &[(
                        "conversations/inspect_a_tool_result/screenshot_preview",
                        "Screenshot preview",
                        "",
                    )],
                ],
            ),
            (
                "conversation_defaults",
                "Conversation defaults",
                &[&[(
                    "conversations/conversation_defaults/new_chat_defaults",
                    "New chat defaults",
                    "",
                )]],
            ),
            (
                "conversation_json",
                "Conversation JSON",
                &[
                    &[(
                        "conversations/conversation_json/saved_entries",
                        "Saved entries",
                        "",
                    )],
                    &[(
                        "conversations/conversation_json/empty_event_list",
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
                "paired_devices",
                "Paired devices",
                &[
                    &[("devices/paired_devices/paired_mac", "Paired Mac", "")],
                    &[
                        ("devices/paired_devices/rename_device", "Rename device", ""),
                        ("devices/paired_devices/revoke_access", "Revoke access", ""),
                        (
                            "devices/paired_devices/manual_pairing",
                            "Manual pairing",
                            "",
                        ),
                    ],
                ],
            ),
            (
                "desktop_permissions",
                "Desktop permissions",
                &[&[(
                    "devices/desktop_permissions/computer_use_permissions",
                    "Computer use permissions",
                    "Screen Recording and Accessibility on Mac.",
                )]],
            ),
        ],
    ),
    (
        "ChatGPT",
        &[(
            "sign_out",
            "Sign out",
            &[
                &[("chatgpt/sign_out/signed_in", "Signed in", "")],
                &[("chatgpt/sign_out/confirm_sign_out", "Confirm sign out", "")],
                &[("chatgpt/sign_out/signed_out", "Signed out", "")],
            ],
        )],
    ),
];
