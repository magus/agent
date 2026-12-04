# Group gallery tests and references by flow

## Context

Finding a capture on the board required translating its label to a different test or image path.

## Decisions

- Use the section, flow and state as the path for both platforms. Keep the viewer at the top level.
- Keep iPhone steps that share an app launch in the same XCTest sequence.
- Ignore the system swipe bar only at its known size and position on the iPhone 17e.

## Changes

- Renamed the shared Mac and iPhone service mock to `mock_workspace_service.rs`.
- Grouped Mac interaction tests and their Swift steps by feature under `tests/ui/`. Moved
  the saved conversation and its fixture there. Shared launch code and the loopback sandbox
  profile live under `tests/apple/mac/`. The simulator driver lives under `tests/apple/iphone/`.
- Registered `tests/apple/unit/apple_unit_tests.rs` in Cargo beside the three Swift unit tests.
- Moved the Rust entry point and gallery order into `screen_gallery.rs`. Moved each flow’s steps
  and full reference images under `screens/`. Shared capture and comparison code lives in `core/`.
- The test writes image results. The worker exports the report and builds the viewer once at
  the end of the batch. The exported report includes the exact reference used for each platform.
- Documented account setup, privacy grants, the daily command, and restarting the test desktop
  in the root README. The account and worker launch mechanism stayed the same.

## Verification

- Cargo listed the same 139 tests before and after the feature moves, accounting for the new
  module paths. The Mac UI driver compiled with the extracted Swift steps. No UI tests ran.

- The gallery catalog maps to 4 sections, 14 flows and 35 state directories. They contain all
  67 base captures and 19 alternate references.
- Rust test compilation and viewer tests passed. Synthetic images verified all four edges of
  the iPhone swipe-bar exception. The same rectangle still fails on Mac and other image sizes.
- The isolated suite passed all 139 Rust tests in 376 seconds during the moves. The final
  capture-list validation and test-name cleanup compiled afterward. The existing worker ran
  the earlier export code. The new viewer build passed separately.
