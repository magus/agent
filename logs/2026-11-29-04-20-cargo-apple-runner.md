# Cargo Apple test runner

## Context

Use Cargo for running Apple tests and keep Python for app packaging. Create integration fixtures
with the same Rust operations and types the workspace service uses.

## Decisions

Keep the full-app integration check separate from the bridge-fixture UI scenarios.

## Changes

- Recorded the fixture naming and placement convention in the project instructions for new tests.

- Grouped the saved-chat test, its conversation entries fixture, Swift driver, and sandbox profile in
  `tests/saved_conversation/`. The service includes the test module to give it access to its types.

- Removed the standalone Python signing-profile tests. They checked sample profiles outside Cargo.
  A physical iPhone install exercises the signing path with the development profile in use.
- Replaced the Python scenario runner and the Rust timing prototype with Cargo tests. Each Mac
  scenario has its own test name and temporary home. The simulator test creates and deletes an iPhone
  simulator.
- Python builds and signs each bundle once for matching inputs. Mac fixture tests share a bundle.
  The simulator fixture and the regular Mac app each use their own build.
- The saved-chat integration check creates records through the service store and serializes the
  production workspace and transcript types. Only the example chat entries come from a JSON fixture.

## Verification

- All 100 Cargo tests passed, including 12 Mac scenarios, the simulator layout check and the
  regular Mac app opening the saved chat. Formatting and Clippy passed.
- Repeated the Mac startup-error check. With the signed bundle cached, Cargo reported 0.98 seconds
  for the test.
