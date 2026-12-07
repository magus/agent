# iphone simulator roles

## Context

Manual testing needs a recognizable iPhone that keeps its data between builds.

## Decisions

- Keep separate manual and test devices. Each test run uses a disposable clone.

## Changes

- Name the manual device Agent Manual and the clean template Agent Test Template.
- Reuse the test template even when it needs to be shut down before cloning.
- Removed the other 15 simulators from the local device set and recorded both roles in AGENTS.md.

## Verification

- Started with the old template booted. The runner shut it down, renamed it in place, and ran
  Welcome on a clone. Retry and relaunch passed. The clone was deleted.
- The gallery comparison failed on the old blank reference and the missing startup error reference.
- Installed and launched the current simulator build on Agent Manual. It remained booted after
  the capture test finished.
