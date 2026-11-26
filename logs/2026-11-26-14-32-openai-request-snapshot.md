# OpenAI request snapshot

## Context

Capture the first OpenAI request in a new chat so changes to instructions, tools, and settings are
visible in review.

## Decisions

- Fix the device names and IDs from the local registry and saved sender metadata so the test runs
  offline. The iPhone sends the message, Agent service runs the loop, and both Macs have computer
  access. Production code determines which tools each Mac advertises.
- Use `gpt-6.2-astra` with medium reasoning for the example request.
- Use the Rust `ToolName` enum for request schemas, dispatch, and advertised capabilities. Device
  commands derive their own tags, which a test checks against the enum. The Apple UI still compares
  tool names as strings.

## Changes

- Generate [openai_request.json](../src/agent/service/chat/snapshots/openai_request.json) and
  [openai_request.md](../src/agent/service/chat/snapshots/openai_request.md) from the same request.
  The Markdown groups settings, shows instructions and message content verbatim, and renders tool
  arguments as TypeScript signatures with named types for nested objects.
- Document the shell result fields in the tool description. Shell returns JSON text for completed,
  rejected, and interrupted calls. It preserves partial output and uses null for unavailable fields.
- Regenerate both snapshots with
  `UPDATE_OPENAI_REQUEST_SNAPSHOT=1 cargo test --offline --lib openai_request_matches_snapshot`.

## Verification

- All 75 workspace tests passed with local socket access. The sandbox blocked socket-based tests
  during the restricted run.
- The tool-name refactor passed the snapshot test without regenerating the expected files. The
  device command test verified the shell and computer tags.
- Cargo formatting, Clippy with warnings denied, and Git whitespace checks passed.
