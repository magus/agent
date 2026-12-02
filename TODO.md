# TODO

- Make the full test suite reliable. Run `cargo test --workspace` repeatedly on the same
  revision with normal parallelism. Record each intermittent failure, including failures that
  pass on rerun. Find and fix each cause. Verify four consecutive full-suite passes without retries.
  Known examples:
  - iPhone `workspace/denied`: the gray drag handle above “Link workspace” sometimes disappears.
  - Mac `chatgpt/sign_out_confirmation`: the Cancel button’s focus ring sometimes disappears.

- Fix Send staying gray in a new iPhone conversation. The screen said Agent could answer
  without a device set up to run commands, but typing `hello test` left Send disabled.
  Reproduce this and check which condition in `ChatModel.can_send` keeps the button disabled.
  Add an iPhone UI test that opens a new conversation with no command devices, types a message,
  checks that Send becomes enabled, taps it, and verifies the service receives the message.
- Check the iPhone Settings menu immediately after switching workspaces. In two simulator
  runs, tapping **ChatGPT account…** left the menu open. Opening the same account after
  relaunch worked. Check whether a person can reproduce the missed tap.
- On a Mac where Agent has never requested desktop access, confirm Request Access lists Agent
  in each macOS privacy pane.
- Verify extending text selection with touch handles on iPhone.
- On iPhone, make **Request access** visible when a workspace invite opens.
  With a fast service reply, the link form sometimes stays in the compact sheet.
  [Local screenshot](.scratch/2026-11-29-19-27-screen-gallery/compact-invite-full.png).

  ```text
  1. Open Agent on an iPhone that has Admin access to workspace A.
  2. Open an invite for workspace B, which this iPhone has not joined.
  3. When Link workspace appears, check whether Request access is visible before scrolling.
      If the sheet opens at full height, dismiss it and reopen the invite.
  ```

- [Desktop permissions](docs/plans/desktop-permissions/README.md). Check when macOS asks for
  capture confirmation during setup, after restart, and after unlock.

## features

- [Workspace clients](docs/plans/workspace-clients/README.md). Pair clients with a workspace
  and choose which devices each client can use.

- [Workspace files](docs/plans/file-transfer/README.md#proposed-workspace-files): upload on one
  device and download later on another, including saving to Files on iPhone.

- [Start Agent automatically after a Mac restart](docs/plans/mac-startup/README.md).
  Test reachability before sign-in and desktop control after login.

- [Always-on agent](docs/plans/always-on-agent/README.md). Ask Agent over iMessage to recall
  a word saved in the app.

- [Remote maintenance](docs/plans/remote-maintenance/README.md). Update a paired Mac without SSH
  and restore the previous build if the update fails.

- agent meta control
  expose an API to the model to control the agent app itself
  combined with chat answer buttons, it could offer buttons to let the model change / open settings pages for the user etc.
  e.g. "Open computer use permissions" button that is a 'response' the model sees and then opens that specific permissions page for the user

- imagegen agent ui for inspo
  access via notch, beautiful black window that seemlessly expands out when we move mouse to notch
  simplify drastically, question everything, start as minimal as possible, it should feel like talking to the computer that has access/control to other computers too

- menu bar item to quickly see devices, active conversations, desktop service status, etc.

- display usage
  is there a way to show our usage? would it require logging or can we get metrics from openai api?
  if it requires logging/metrics we can consider the best way to do something like this so its clean + extensible to answer future usage queries
