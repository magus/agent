# Fix review findings and identify installed builds

## Context

A review of f457d76..985bcf8 found two navigation bugs, a debug build shipped as the
distribution app, a Mac secret key copy that Universal Clipboard can share, and Join
failures with no message. Noah asked to fix all of them, with a Join test. He also asked
to test the iPhone switch taps on his phone, install the latest build there, and show a
version, build time and commit with a dirty flag so he can tell which build is running.

## Decisions

- Pause polling while a membership check is running. Other refreshes still start at once and
  cancel an older check, so an older reply cannot replace newer data.
- Write the build label when the app is compiled and leave it out of the build receipt.
  Otherwise every new minute or commit would rebuild and re-sign the reviewed app.
- Show the label outside the gallery screens because it changes with each build. Mac uses
  About Agent. iPhone uses the Settings app, because production builds have no ladybug.
  Builds with `--debug` also show it in Developer Tools. Noah wants debug builds on his phone
  during development.
- Accept the “Agent Settings” header that iOS puts above the iPhone rows. Adding an “About”
  title showed both, and a page title changed nothing. I removed the section over this
  header, then restored it when Noah said he wants it for production builds.
- Keep the ladybug solid. It used to fade to 35% after two seconds, and Noah could not find it
  on his phone.
- Keep development builds unoptimized. Only the distribution app uses release settings.
- Remove the unused `pending_links` and `request_status` service actions. Commit 52247b4 added them for the
  old app and d643f26 removed the screens that called them. The app gets pending requests from
  the workspace list and Devices replies it already loads.
- Keep the saved decision on each join request. Cancelling still uses it to refuse a request
  that an Admin already approved.

## Changes

- `AppNavigation.swift` waits for each check before scheduling the next poll. ⌘, is off while
  a Devices sheet is open. `Devices.swift` reports its sheets through a binding.
- `CopyField.swift` keeps the Mac secret key on this Mac. Invite links can still sync.
- Join ignores spaces around a pasted key and shows “Secret key not recognized” or
  “Invite not recognized” when the service finds no workspace.
- `build_app.py --distribution` builds Rust with `--release` and Swift with `-O`. AgentApp went
  from 42 to 15 MB and the `agent` tool from 27 to 5.5 MB.
- `build_app.py` labels each build, such as `0.1.0 · 2026-12-22 23:15 · 985bcf8-dirty`.
  `CFBundleVersion` is now the build time. Documented in `packaging/apple/README.md`.
- Deleted the test that only checked `request_status`, and the lines in two other tests that
  read these actions. The test where two Admins answer at once now checks the result in the
  workspace list. The Devices test checks the whole pending request.
- `WorkspaceList.swift` no longer allows for a reply without `pending_requests`.
- `DebugButton.swift` draws a solid button with no fade. The iPhone build steps use `--debug`.
- Added UI checks for a service outage, ⌘, over both Devices sheets, a key with a trailing
  space, an unknown key and invite, and the About Agent label.

## Verification

- `tests/run.sh` passed in 253 seconds with no gallery reference changes. Lint passed.
- Undid each fix temporarily and ran its scenario. The outage check never saw Offline,
  Settings opened after a Devices sheet closed, and Join ignored the key with a trailing
  space. Restored the files and reinstalled both review apps from the fixed source.
- The distribution app built, passed signature checks and its `agent --help` ran. The app
  itself was not opened, and the skipped `deploy_test::install_and_restore` was not run.
- On Agent Manual, the ladybug stayed solid after the old fade delay and opened Developer Tools
  with the build label.
- `.currentHostOnly` still pastes on the same Mac. Universal Clipboard was not tried between
  two devices.
- Installed the 23:15 build with the debug overlay on Noah's iPhone at 23:39, after he
  unlocked it. The phone now reports bundle version 20261222.2315. The previous build
  reported 1, so its date is unknown. Noah opened it and found the faded ladybug. The phone
  runs iOS 27.0.1. Every simulator and the test VM run iOS 26.5.
- After the ladybug and Settings changes, `tests/run.sh` passed again in 241 seconds and
  installed both review apps. Installed the 23:45 debug build on the iPhone at 23:50.
- Noah tried quick switch taps on his iPhone, using steps that included changing rows, and
  saw no misses. The misses remain a Simulator-only observation, so the 300 ms test press stays.
- With the pending request list now mandatory, Agent Manual still loaded its workspace from
  the live service. The Mac mini service was not updated. It still accepts the removed actions.
- The next full run passed every interaction but failed on the Mac `remove_admin` image. The
  Admin switch behind the dialog was off but still drawn enlarged, as if pressed. A temporary
  test opened that dialog 24 times with the new sheet tracking and 24 times without it. The
  switch never stuck in either. The cause is unknown.
- Installed the 23:58 debug build on Noah's iPhone at 00:04. All iPhone tests had passed.
- The run after that failed because restoring the temporary test kept old file times. Cargo
  reused a test runner that skipped three Devices scenarios. After forcing a rebuild, the
  full suite passed with every Devices scenario and no gallery reference changes. It
  installed both review apps.

## Follow-ups

- Watch for the Mac switch that stays drawn as pressed behind the Remove access dialog.

- Someone whose join request is denied or expires sees it disappear with no message. Noah is
  fine keeping this simple for now.
