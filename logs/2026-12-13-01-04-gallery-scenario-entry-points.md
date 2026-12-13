# gallery-scenario-entry-points

## Context

Each gallery scenario repeated its module name in the function name and a re-export.

## Decisions

Use an explicit module index and a single `run` function per scenario. Keep scheduling in
the shared list without a registration macro.

## Changes

Updated the four scenarios, their index, the execution list and the gallery instructions.

## Verification

Stand-in functions confirmed Mac ordering, iPhone grouping and continuation after errors.
Both platform tests compiled and appeared in the test list. All five lint tests, formatting,
Clippy and diff checks passed. No UI tests ran.
