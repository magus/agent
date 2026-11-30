# Regular app tests

## Context

Run UI checks against the signed apps used on Mac and iOS. Give each instance a disposable
workspace and keep response timing and failures in the test service.

## Decisions

- Build with the normal packaging commands and share the bundle across tests in the same process.
- Keep the saved-conversation integration check on a disposable real service.

## Changes

- Cargo uses the ordinary Mac and simulator packaging commands. One build per platform supplies the
  UI tests. The two builds take turns writing shared renderer and icon outputs.
- Mac tests launch the bundle executable directly. Each instance has its own temporary home,
  preferences, certificate, and loopback service. Accessibility actions target its PID. Tests that
  use keyboard focus, sheets, or app menus take an exclusive desktop lock.
- The mock uses the normal device transport and production service request, listing, conversation,
  and record types. A scenario can intercept a request and wait on a channel before replying.
- The simulator test installs the normal app on a newly created simulator, passes it the mock
  endpoint, and uses XCTest to open the JSON viewer. The runner deletes the simulator afterward.
- Removed the Swift bridge fixture app, both Python test builders, the custom build cache, and
  the test-only packaging options. Packaging changes are limited to the README and the approved
  deletion of the standalone signing tests.

| Original scenario       | Replacement coverage                                                                                                                                                                                                                                                                          |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Layout (Mac and iPhone) | Open the real JSON viewer and find the long line. Use the bundled renderer in native WebKit to scroll its last character into view, measure four newline forms, and check block and inline code.                                                                                              |
| Answer buttons          | Click Afternoon. The mock validates the chat, request ID, and label before returning the reply shown in chat.                                                                                                                                                                                 |
| Rename peer             | Rename the registered Office Mac to Studio through Devices, then restore its reported name.                                                                                                                                                                                                   |
| Copy receipt            | Open the completed file-copy receipt and read its SHA-256 verification text.                                                                                                                                                                                                                  |
| Desktop permissions     | Click the chat action and verify the Desktop Permissions window appears.                                                                                                                                                                                                                      |
| Long history            | Open 32 question/reply pairs and check for the latest visible reply while sampling the number of accessibility web areas.                                                                                                                                                                     |
| Startup error           | Cause a real filesystem initialization failure and verify the startup heading and retry button appear without the OS diagnostic.                                                                                                                                                              |
| Switch service          | Open two conversation JSON windows. Select another workspace through its sheet and verify both windows close and the other chat opens.                                                                                                                                                        |
| Conversation error      | Hold the stop response, select another chat and release the error. Verify it belongs only to the original chat. Switch workspaces with another stop outstanding, return, and verify the error is gone. The focused workspace-errors check delivers a stale error after two workspace changes. |
| Chat error              | Fail a real app action. Measure the multiline global error in the top half of the chat window.                                                                                                                                                                                                |
| Connection error        | Fail the list request to the other workspace. Verify the connection sheet shows the service error.                                                                                                                                                                                            |
| Find                    | Close the chat window, invoke Find, and type into the focused title search field in the reopened window.                                                                                                                                                                                      |

The original fixture also ran a restart-backoff check when it launched. Cargo runs that check
directly against the Swift type. The saved-chat integration still links and opens a conversation
through an isolated real service, independent of the mock.

## Verification

- The first signed Mac saved-chat check passed. Build time was 17.56 seconds.
- Claude Opus 5.5 Medium identified an ordering gap in the delayed-error assertion. The Mac test
  revisits the second chat after observing the error in the first, so a late global error cannot
  pass unnoticed. A focused check covers a return to the original workspace before the old
  operation finishes.
- WebKit on iOS used a different text size from the computed CSS line height. The layout check
  measures known one- and two-line paragraphs at the same size and verifies the actual text
  height. Both platforms passed the focused layout run.
- `cargo test --workspace` passed all 104 Cargo tests. The output recorded one normal Mac app
  build (18.16 s) and one normal simulator app build (12.87 s). Both bundles identified as
  `com.iamnoah.agent`; the Mac bundle had a timestamped Developer ID Application signature.
- After the build, Mac UI scenarios took 0.53–5.58 s from app launch through cleanup. The real
  service saved-chat check took 1.58 s. The iOS XCTest took 10.77 s, excluding simulator setup.
  Two concurrent Mac processes each read its own reply and rejected the other process's reply.
  Simulator inventory confirmed the test device was removed.
- `cargo test --lib service::mac_ui::long_history -- --exact` ran just that scenario after the
  final Swift polling change (19.23 s app build, 2.54 s app runtime). Formatting and Clippy with
  warnings denied passed. The packaging diff contains only the README and deleted signing tests.
- Exported the staged migration without the later packaging cache. All 104 tests passed in
  that copy with the original builder. Formatting and Clippy with warnings denied also passed.
