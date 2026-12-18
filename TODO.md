# TODO

## fix

- Fix intermittent workspace switching on iPhone. Dismiss Add workspace by dragging the
  grabber down, then swipe up on Quiet Lake in the short list. The picker sometimes closes
  and selects Quiet Lake. It should stay open with Amber Grove selected. Check whether this
  also happens by hand. See the [Workspaces log](logs/2026-12-17-12-39-workspaces.md#follow-ups).

- Investigate the intermittent iPhone XCTest animation timeout after returning from Home
  in Join. Keep the toast deadline and screenshot stability checks. See the
  [Tahoe gallery log](logs/2026-12-16-02-18-tahoe-gallery.md).

- [Central service availability](docs/central-service.md#availability). Move the service off
  the Mac mini to dedicated remote infrastructure. Target 99.99% availability. With every Mac
  off, verify that the iPhone can open a workspace and continue a conversation.

- Evaluate removing Python from the build and test tooling. Move Apple builds, signing,
  review-app installation and gallery publication to Rust if that simplifies the toolchain.
  Share one implementation for hashing inputs. Verify incremental rebuilds, stale gallery
  detection and atomic publication. Inventory remaining Python entry points, including the
  desktop responsiveness monitor, before dropping the dependency.

- Make the Mac UI tests work while the MacBook is locked. During a locked run, macOS
  returned the Agent and Finder applications as their own accessibility windows on the
  background `tests` desktop. After unlock, the same Finder process returned its window.
  Reproduce the failure, fix it, and verify that the full suite passes and captures the Mac
  gallery with the MacBook locked from start to finish, without a sign-out or manual recovery.

- Investigate Dock access while the Mac mini stays locked. Its last locked screenshot had no
  Dock even with auto-hide off. Test whether Agent can reveal the Dock and click a visible icon.
  If the Dock stays hidden, test another way to open an app, reopen a window after it closes,
  and select a specific window when several are open. Minimize a known Finder window before
  locking the mini, then verify in a screenshot that Agent restored that same window.

- Check the iPhone Settings menu immediately after switching workspaces. In two simulator
  runs, tapping **ChatGPT account…** left the menu open. Opening the same account after
  relaunch worked. Check whether a person can reproduce the missed tap.

- On a Mac where Agent has never requested desktop access, confirm Request Access lists Agent
  in each macOS privacy pane.

- Verify extending text selection with touch handles on iPhone.

- [Desktop permissions](docs/plans/desktop-permissions/README.md). Check when macOS asks for
  capture confirmation during setup, after restart, and after unlock.

## features

- [Invitation pearl](docs/plans/invitation-pearl/README.md). Add the animation in one commit
  once Devices, Join workspace, Workspaces, and Workspace support the full invite flow.

- [Workspace clients](docs/plans/workspace-clients/README.md). Pair clients with a workspace
  and choose which devices each client can use.

- [Workspace files](docs/plans/file-transfer/README.md#proposed-workspace-files): upload on one
  device and download later on another, including saving to Files on iPhone.

- [Keep Agent.app available on Mac](docs/plans/mac-startup/README.md). With startup enabled,
  launch at login, reconnect after interruptions, and restore the desktop helper. Verify
  access while locked and report when desktop control needs sign-in.

- [Always-on agent](docs/plans/always-on-agent/README.md). Ask Agent over iMessage to recall
  a word saved in the app.

- [Remote app updates](docs/plans/remote-app-updates/README.md). Update Agent.app on a paired Mac
  without SSH and restore the previous build if the update fails.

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
