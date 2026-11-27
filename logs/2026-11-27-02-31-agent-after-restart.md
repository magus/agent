# Plan for Agent after a Mac restart

## Context

Noah wants the mini to remain reachable after a restart, even before anyone signs in.

## Decisions

- Track startup before sign-in and desktop availability after sign-in as separate tests.

## Changes

- Added the Mac startup plan and linked it from TODO.md.

## Verification

- Checked the central service installer, the desktop helper's launch instructions, and the
  mini's observed state after the macOS 27.2.1 upgrade.
- Added the verified boot and process times to the plan. The first SSH check succeeded about
  seven minutes after boot. The central service was queued at 02:01 and its current process
  started at 02:31. Its launch trigger is unknown.
