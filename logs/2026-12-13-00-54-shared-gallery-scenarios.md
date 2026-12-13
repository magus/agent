# shared-gallery-scenarios

## Context

The Mac and iPhone runners each listed the same scenarios and combined their results by hand.

## Decisions

Use ordinary Rust functions and one ordered list. Mark Join for the second simulator and
run everything else on the first by default. Keep gallery presentation order independent.

## Changes

Converted the four scenarios to standalone functions. Both platforms use
`runners/scenario_list.rs` and the same execution loop. The loop continues after
an error and returns the first failure. Updated the gallery README.

## Verification

A focused check with stand-in functions verified Mac order, iPhone grouping and continuation
after two failures. Both platform tests were discoverable. All five lint tests, formatting,
Clippy, the gallery freshness unit test and diff checks passed. No UI tests ran.
