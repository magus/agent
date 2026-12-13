# focused-gallery

## Context

Run one Mac or iPhone scenario without adding capture routing for each new screen.

## Decisions

Remove the first version's mapping from screenshot paths to scenarios. A focused run
checks the registered images the scenario wrote. A full run still requires every image.

## Changes

Select scenarios in the shared list and skip empty simulator groups. Keep the published
gallery intact.

Rename the verifier, isolate stale file cleanup and reject unregistered screenshots
from the raw XCTest folder. Keep regression tests for cleanup and coverage in the repo.

Require each PNG to match the running platform, even when other captures are valid.

## Verification

Mac Secret key matched five images including the Admin workspace in 36 seconds.
iPhone Join matched ten images on one simulator in 63 seconds. The published report
hash stayed the same. Clippy, formatting, shell syntax and whitespace checks passed.

The first invalid-name check used an already removed test binary. The current binary
rejected the unknown name before simulator setup.

After the rename, all five gallery unit tests passed. Four permanent tests cover stale
images and key metadata, empty runs, missing states, unregistered paths and extra PNGs.
The copy test verifies that the file remains available after the error. The first lint
command used the wrong working directory. The repository lint script passed from the
root. No UI tests ran after the verifier changes.

All six gallery unit tests and the lint script passed after platform validation.
The mixed-image regression test verifies both platforms report the wrong path and expected filename.
