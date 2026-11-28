# Screen gallery

## Context

Review related screens together after UI changes. Existing chat checks cover individual behaviors.

## Decisions

- Defer the implementation. Keep the plan and the observations from the simulator trial.

## Changes

- Tried a screenshot runner with sample data on a disposable simulator. Removed the runner,
  its test hooks, and the packaging instructions when the workstream was deferred.

## Verification

- Captured nine iPhone simulator states in each appearance, all at 1170 × 2532 pixels.
- Inspected the invite beside the already-linked state. The invite opens with its action offscreen.

## Follow-ups

- Resume from [the gallery plan](../docs/plans/screen-gallery/README.md) in the next workstream.
