# Plan automatic cleanup of saved calls

## Context

The Mac and the workspace service save each tool call so an app that lost the answer can ask again.
Nothing deletes them, so pictures of Noah’s desktop stayed on both Macs after testing. The service
moves to a public server in step 2.

## Plan

Build step 1c of the [workspace clients plan](../docs/plans/workspace-clients/README.md#build-order).

## Decisions

- Delete a call’s screenshot and output a day after it ends, on the Mac and on the service. Keep a
  small record, so repeating the call never runs it again. Noah approved this on December 28, 2026.
- Do this before step 2, so no old screenshots reach the public server.

## Changes

- Added step 1c and its check to the plan.
- Permanently deleted the 48 screenshots from the step 1 tests, 24 on each Mac, with Noah’s approval.

## Verification

- Before deleting, matched all 24 files on each Mac to a saved test call from December 27 or 28. The
  other 23 screenshots on the MacBook are from November and were left alone.
- The mini still has its 111 saved call records and no screenshots.
