# Keep partial gallery captures

## Context

A failed iPhone UI check could discard earlier screenshots and prevent gallery review.

## Decisions

- Copy screenshots after each iPhone flow and report missing states using the existing viewer.
- Keep the source freshness check in Cargo as gallery_test.rs beside the CLI.
- Show missing screenshots with a red Error label throughout the gallery.

## Changes

- Continue independent capture flows after a UI check fails and keep the failing test status.
- Publish the available platform report if the other is missing. Keep the freshness check.

## Verification

- A fixture made both iPhone UI flows fail after saving one screenshot each. The actual Rust
  test failed, compared both images, and reported four missing captures. The fixture substituted
  simulator commands and used the real comparator and local service.
- Publishing a fixture with only a Mac report produced six Mac images and six missing iPhone
  entries, then reported failure. No real simulator or Mac UI suite was run.
- The Cargo freshness test, viewer build and tests, Rust formatting, and shell syntax passed.
- Rebuilt the gallery viewer and rendered the partial-run preview in Chrome. Four missing iPhone
  captures showed red Error markers next to orange Mac changes. Both viewer tests passed.
