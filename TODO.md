# TODO

## fix

- Measure gallery performance after the XCTest migration lands. Record a baseline for each
  platform on the same machine. Time each xcodebuild call, compilation, app launch, wait and
  screenshot comparison. Separate the one swiftc build per platform from the process launched
  for each image. Compare wall time, CPU, memory pressure and desktop responsiveness.
  Try one change at a time in a separate follow-up. Check for elements before waiting, batch
  cases in one XCTest session with isolated services, reuse compiled test products across VM
  runs, and measure caching or batching the comparator. Verify the same captures and assertions.

- Evaluate removing Python from the build and test tooling. Move Apple builds, signing,
  review-app installation and gallery publication to Rust if that simplifies the toolchain.
  Share one implementation for hashing inputs. Verify incremental rebuilds, stale gallery
  detection and atomic publication. Inventory remaining Python entry points, including the
  desktop responsiveness monitor, before dropping the dependency.

- Keep the MacBook responsive during tests. Measure builds, individual test groups, simulator
  startup, and recording separately to find what causes stalls. Compare lower and higher
  concurrency on the same workload. Record elapsed time, CPU use, memory pressure, and how
  responsive the desktop feels. The MacBook became hard to use during the Mac gallery, before
  the iPhone tests started, even with two threads. A blank AppKit window on the background
  desktop reproduced a slow window-server reply before capture. The runner now cancels on a
  350 ms timeout. Find a way to finish the Mac UI tests and verify ordinary desktop use.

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
