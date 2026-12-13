# module-indexes

## Context

The Rust layout check only inspected `mod.rs`. Renaming a module index let it contain
implementation code without triggering the check.

## Decisions

Check external child declarations as well as filenames. Keep crate entry points and
test-only companion modules available.

## Changes

Documented the directory convention in `AGENTS.md`. The lint uses Cargo to identify crate
roots and reports misplaced definitions with filenames, line numbers and source text.
Added regression tests for renamed indexes, allowed declarations and test companions.

## Verification

The lint flagged both `screen_gallery.rs` and `scenarios/scenarios.rs` in one run against
the old gallery layout. All four lint tests passed after the reorganization. Formatting,
Clippy and diff checks passed.
