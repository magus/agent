# Review the remote maintenance plan

## Context

The user asked whether the plan still applies, then asked to rename, rewrite and stage it.

## Decisions

- Keep a short plan for remote Agent.app updates. The original suggestion
  to keep only a TODO would lose the authorization, signature, recovery and data checks.
  Keep workspace service deployment separate.

## Changes

- Renamed the plan to [Remote app updates](../docs/plans/remote-app-updates/README.md).
  Replaced the old checklist and migration notes with a proposed flow and tests.
- Updated the links in `TODO.md` and the file transfer plan.

## Verification

- The plan still lists file transfer as pending. The device service implements it and tests
  a 65 MiB copy. The CLI now uses `agent service device request.json` on the service host.
- The [November rollout](2026-11-26-23-57-window-capture.md) restored the previous build
  after a failed check. Found no reusable remote updater in the repository.
- Compared the TODO and Mac startup plan. Neither says how to recover when the new app
  fails to start and the original connection is gone.
- Verified all new links and checked the staged diff. The unrelated iPhone TODO stayed
  unstaged. No live update attempted.
