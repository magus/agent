# Link plans from TODO

## Context

Active plans under `docs/plans` are linked from `TODO.md`.

## Decisions

- Remove completed items from `TODO.md`.

## Changes

- Commit `b51898b` added the missing plan links. The test migration removes the completed Cargo item.

## Verification

- Verified that the six remaining plan links each appear once.
- `git diff --check -- TODO.md` passed.
