# rust-module-layout

## Context

Keep implementation out of Rust module indexes.

## Decisions

Check Rust syntax in a Cargo test. Comments and conditional module declarations remain valid.

## Changes

Grouped source-code checks under `tests/lint/`. Cargo discovers the suite through `main.rs`.
Run formatting, Clippy, and the source checks together with `tests/lint/run.sh`.

Moved `local_service_file` into its own file so the devices module passes the check.

## Verification

The test caught the function in devices/mod.rs before the move and passed afterward.
