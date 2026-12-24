# shared-app-state

## Context

Reopening Devices showed three placeholder rows even with one known device. Noah wants
the Apple apps to retain discovered workspace data in memory and render it immediately,
including after switching away and back.

## Decisions

- Keep the existing first-load skeletons. Refresh previously loaded data in place.
- Keep data per workspace for the current app session. Do not persist device lists to disk.
- Stop polling when Devices closes. Invalidate privileged data on membership or Admin loss.
- Show pending edits over confirmed data and roll back just the failed change. Check Admin
  access against the confirmed membership. Keep recovery keys and invitations out of the cache.

## Changes

- Both Apple apps own an observable `AppState`. The picker, workspace, Settings and Devices
  read the same `WorkspaceState` for each ID. The selected workspace preference is unchanged.
- Added a controlled second visit in the shared Devices UI test. The service holds its reply
  until the previous rows are visible, then adds a device to check the refresh.

## Verification

- The sandbox blocked Xcode's Swift macro server. Running outside it exposed a stale view
  reference. Fixed it and passed the Mac type check.
- The Swift state test passed switching and reordering workspaces, offline refresh,
  rollback, a read racing a save, access loss and regrant, and relaunch. All 130 non-UI
  checks in the suite passed.
- Checked the independent review's concern about two simultaneous membership loads.
  Both apps use a single navigation task. Every new load changes its revision, and a
  cancelled or superseded reply cannot update the model.
- `tests/run.sh` passed on the first attempt in 304 seconds. Mac and iPhone both showed
  saved rows before the delayed reply and the new device afterward. All 79 images matched
  with the existing references. The gallery freshness check and `tests/lint/run.sh` passed.
- The installer verified the MacBook app and desktop helper and the Agent Manual simulator
  app. The Mac executable matched the VM. The Mac mini service was unchanged.
- Noah approved the UI after review.
