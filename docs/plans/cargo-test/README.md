# Run the full test suite through Cargo

On a supported development Mac, `cargo test --workspace` should run the Rust tests, renderer
tests, macOS UI scenarios, and iPhone simulator checks. Today only `make test` runs them all.
A stale startup-screen assertion went unnoticed because the documented Rust checks passed.

## Implementation

1. Add a Cargo integration test entry point for the renderer and native suites. Reuse their
   existing checks. Build the Swift test app once per platform and run its scenarios against
   the production views. Keep a focused command for rerunning one failing scenario.
2. Give each native scenario one definition of success. Swift owns assertions about controls,
   text, and navigation. The launcher needs the scenario name, its result, and diagnostics on
   failure. Remove the list of expected English output strings from the Python runner. Preserve
   detection of crashes, timeouts, and apps that exit before completing a check.
3. Compare the native test launcher with the existing Apple packaging script. Reuse the build
   and signing steps that match. Keep Python if it serves as a small packaging or simulator
   helper. Decide whether to replace it after seeing what remains. Keep Agent’s bundle ID,
   temporary test preferences, and disposable simulator.
4. Keep renderer behavior tests in JavaScript. Give `checkLayout.js` a name that explains its
   job and keep it beside the Swift test that runs it inside WebKit. Scrolling and line wrapping
   need measurements from the rendered page.
5. Update the root README with the Cargo command and its prerequisites. On a supported Mac,
   report a missing simulator runtime or renderer dependency with the step needed to install it.
   Once the suites run through Cargo, retire the Makefile wrapper. Keep formatting and Clippy
   documented as separate checks.

## Verification

Run the new command from a clean checkout on a supported Mac and compare the scenarios against
the existing suite. Temporarily break a native assertion and a renderer assertion in turn.
Each run must exit with a failure and identify the failing check. Restore both assertions and
verify a full pass. Confirm the simulator is cleaned up on failure as well as success.
