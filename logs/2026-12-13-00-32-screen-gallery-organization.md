# screen-gallery-organization

## Context

Shared runner code sat beside screen scenarios, making the scenarios harder to find.

## Decisions

Keep only the four scenarios and their module index in `runners/scenarios/`. Group shared
code by purpose so filenames show which screens the gallery exercises.

## Changes

Moved shared code into `core/runner/`, `core/service/` and `core/capture/`. Renamed
`TestHome` to `TempDir` and `start_isolated_service.rs` to `isolated_service.rs`.
Updated the gallery README and shell test filters for the new module paths.

## Verification

The gallery freshness unit test, formatting, Clippy, shell syntax and diff checks passed.
Listing tests selected one UI runner per platform and left 89 library tests with both
runners excluded. No UI tests ran.
