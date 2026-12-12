# Simplify screen gallery runners

## Context

Adding a gallery case required a driver switch, build registration, and per-state screenshot copying.

## Decisions

Use the same workspace role names on both platforms. Keep each capture in the test that reaches it.

## Changes

- Put the Mac and iPhone runners together under `runners/`.
- Discover named Mac cases at compile time and let Xcode discover iPhone test sources.
- Save each image at its final relative path. Copy each simulator’s gallery before deleting it.
- Use the gallery layout to check expected captures and report a missing file by path.

## Verification

- A disposable Swift case compiled and ran by name with no registry or build-list edit.
- The six renamed reference images matched their previous contents byte for byte.
- The full suite passed in 101 seconds. Both platform galleries matched their references,
  and the installed MacBook and Agent Manual apps passed verification.
