# Track Dock access on the locked Mac mini

## Context

The Dock was absent from a locked capture even with auto-hide off. Noah asked to track this case.

## Decisions

Leave the implementation open until a locked-session test shows which actions work.

## Changes

Added the investigation under fixes in TODO.md, with a Finder window restoration test.

## Verification

Checked the active TODO against the November 26 Dock log. Only the unlocked reveal had been tested.
