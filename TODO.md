# TODO

## fix

- Run the full test suite on another Mac by default so it doesn’t slow down the MacBook.
  Compare hosted macOS runners with the Mac mini and choose a low-cost, reliable option.
  Keep quick, one-off tests easy to run locally.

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

- [Workspace inbox](docs/plans/inbox/README.md). Next up. Give each workspace an inbox that you,
  Agent, and any program with an inbox URL can add items to. It will be the main way the always-on
  agent receives work and wakes itself up. Start with the data model and service.

- [Messages tool](docs/plans/messages-tool/README.md). Let Agent read, send and wait for
  iMessage and SMS texts on a Mac without computer use, using imsg. Use the Messages window only for
  extras such as reactions and edits. Start by running imsg through the existing `shell` tool.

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

- [Interactive replies](docs/plans/interactive-replies/README.md). Let Agent offer answer
  buttons, show visual comparisons and open the right settings from a conversation.
  Start with one question you can answer on Mac, iPhone or over iMessage.

- imagegen agent ui for inspo
  access via notch, beautiful black window that seemlessly expands out when we move mouse to notch
  simplify drastically, question everything, start as minimal as possible, it should feel like talking to the computer that has access/control to other computers too

- menu bar item to quickly see devices, active conversations, desktop service status, etc.

- display usage
  is there a way to show our usage? would it require logging or can we get metrics from openai api?
  if it requires logging/metrics we can consider the best way to do something like this so its clean + extensible to answer future usage queries
