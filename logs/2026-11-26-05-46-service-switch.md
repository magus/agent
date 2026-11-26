# Switch the app connection

## Context

The user wants the main window to follow the active service, old sheets and JSON windows to
close, and late conversation errors to stay within the connection that started the action.

## Decisions

- Identify each JSON window by conversation ID. Resolve its service in the client.
- Clear transient errors on a service change. Keep pending deliveries and drafts on disk.

## Changes

- Removed ConversationTarget. Each JSON window takes a chat ID and closes on a connection change.
- Cleared connection-specific state and sheets when a new service snapshot arrives.
- Captured the chat ID for Stop and Retrieve and ignored results from previous connections.

## Verification

- The Mac UI suite passed with simulated services. Connect loaded the new conversation and closed
  two JSON windows and the sheet. A delayed Stop error stayed in its original conversation and
  was discarded across a switch away and back. Find missed focus once on an earlier run.
- All 63 Rust library tests passed with local sockets enabled. Built and signed the Mac app.
- Rust formatting and Git whitespace checks passed.
