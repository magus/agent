# Full-app saved conversation test

## Context

The Swift fixture app checks production views with a substitute Rust bridge. Opening a saved
chat through the packaged Agent.app also exercises startup, workspace access, storage, the
service response, client decoding, sidebar selection and rendering.

## Decisions

- Keep the existing suites. Add one full-app scenario and reuse the normal Mac packaging code.
  A local signature keeps the helper identifiers and hardened runtime. Developers do not need a
  Developer ID certificate or a previous Agent installation.
- Keep a one-time copy of two entries from a short conversation on the current service. Replace
  its message text, device name and identifiers. Preserve field types, entry order and nulls.
  Generate the workspace, chat IDs, credentials and service port for each run.
- Seed stored conversations, then let the service serialize each response. During development,
  the real service rejected a string where the fixture needed a sender object. Correcting the
  export preserved the original structure. A canned response would have skipped that check.

## Changes

- `cargo test --test saved_conversation` builds the app, starts its bundled service with an empty
  temporary home, and launches the regular UI. A loopback-only session uses ephemeral device
  identities and skips tailnet discovery. A network restriction on both processes prevents
  contact with remote IPs. Build tools run in their normal environment.
- The UI driver addresses only the launched PID. It links with the temporary workspace key,
  checks that “Empty chat” is selected, selects “Picnic plans,” and looks for the assistant reply.
  The Rust test also verifies the selected chat ID in the isolated client state.
- The local session stores Agent preferences in its own file. A separate Foundation probe showed
  that setting HOME and CFFIXED_USER_HOME alone still shared a preferences domain with the normal
  user. WebKit already uses a nonpersistent store for the renderer.
- Documented the focused Cargo command and macOS Accessibility prerequisite in the root README.

## Verification

- From a disposable checkout, changing only the expected reply made Cargo exit 101. The failure
  named the missing text and showed the actual saved reply. Restored the expectation.
- Checked the temporary app and service paths after both an assertion failure and a pass. The
  app, desktop helper, service process and temporary data directory were gone.
- Claude Opus 5.5 Medium reviewed the test and isolation. Verified the starting and ending
  selection, scoped the app's preferences, and reused the Mac signing steps. This scenario covers
  ordinary completion and assertion failure. It does not exercise notarization or forced
  termination of Cargo.
- Verified the network restriction denied an external IP and allowed loopback. With it active
  on the app and service, the wrong-message check failed and the restored full-app check passed.
  The live client selection and Agent preference keys had identical hashes before and after
  the restored run. The app and service had identifier `com.iamnoah.agent`, the desktop helper
  had its normal helper identifier, and all three signatures included the hardened runtime.
- The restored clean checkout passed formatting, Clippy with warnings denied, and
  `cargo test --workspace`: 85 Rust tests, five renderer tests, 12 fixture Mac scenarios,
  the new full-app Mac test, and the iPhone simulator check. The pre-existing opt-in Rust
  launcher comparison stayed ignored.
- Timed the same scenario five times against one signed build. Each run started its own app
  and service, linked a fresh workspace, verified the reply, and cleaned up. Cargo reported
  1.49, 0.89, 0.92, 1.09, and 0.92 seconds. Median runtime excluding the build was 0.92 seconds.
