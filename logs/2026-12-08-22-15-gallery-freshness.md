# Check gallery capture freshness

## Context

The gallery showed an experimental Copy icon after the app restored the original.
Publication and review need to catch source changes even before a commit.

## Decisions

- Compare working file contents with a fingerprint taken before the app builds.
  Treat a gallery without a capture record as unverified.
- Keep the gallery commands in one Python file beside the gallery README. Keep the report writer
  with the capture code and the web build in the viewer.
- Run the stale-capture regression test through the existing Cargo gallery module. Keep the separate check for
  sharing a gallery after the suite has finished.

## Changes

- Add the source ID to capture reports and check it before publication and review.
- Consolidate the Python scripts into `gallery.py` beside `gallery_test.rs`. The runner calls
  `source-id` and `publish`. Reviewers call `check`. Move the Rust writer into `core/capture/`.

## Verification

- Exercised all three CLI commands in an isolated checkout. Published a 12-capture fixture using the fingerprint of an uncommitted Copy icon edit.
  Restoring the original icon made both checks fail. The publisher kept the previous report.
  An untracked Swift file also changed the fingerprint.
- The Cargo test invokes the CLI and passed for unstaged and staged changes. The standalone
  Python test and its shell step were removed. `bash -n tests/run.sh` passed.
  The full Mac and iPhone suite was not rerun for this wiring change.
- The Python regression test passed for unstaged and staged edits. The Rust library test binary
  and gallery viewer built. Both viewer tests, Rust formatting, and shell syntax checks passed.
- The current gallery predates fingerprinting. The review command exited with status 1 and
  requested a fresh capture run. Verification used existing captures and an isolated Git repo.
