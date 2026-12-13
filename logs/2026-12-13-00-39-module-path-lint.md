# module-path-lint

## Context

Six Rust module declarations gave files a different name at their call sites.

## Decisions

Match each explicit module path to the file stem or the parent directory of `mod.rs`.
Keep each screen's service under its screen name.

## Changes

Added the path check to the existing Rust source scan. Each screen now exposes its own
`service` module. Scenarios call it directly, as in `welcome::service::start()`.
Renamed the other modules to `build` and `workspace_isolation_tests` to match their files.

## Verification

The lint reported all six original mismatches together. All five lint tests, gallery freshness,
formatting, Clippy and diff checks passed after the changes. The sandbox blocked the workspace
isolation test's loopback listener. The test passed with loopback access. Both UI runners
appeared in the test list. No UI tests ran.
