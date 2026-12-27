# Show new screens in the main gallery

- [Screen gallery guide](../tests/ui/screen_gallery/README.md)
- [Test retries log](2026-12-23-16-27-test-retries.md), which added the old rule

## Context

Noah opened the main gallery to review Clients and it was not there. Commit `6ee7cb1` stopped
broken runs from replacing the gallery with missing screens. It also treated every new or changed
screen as a failure, so the screens that needed review stayed in the run's own folder.

## Decisions

- Replace the main gallery whenever the tests pass and every screen was captured. New and changed
  screens are marked there. Keep it unchanged after a failed test or a missing screen.
- Keep the exit code at 1 until every screen has an approved reference, so a visual change still
  stops the suite and the review app install.

## Changes

- `gallery.py` counts screens to review separately from missing ones.
- Each platform writes a `passed` file when its UI tests pass. `tests/run.sh` uses it to tell a
  failed test from a screen to review, since both fail the platform's Rust test.
- Updated both test guides.

## Verification

- All 13 tests in `python3 tests/run/run.py` passed. New ones cover new and changed screens in
  single, gallery and repeat runs, and a new screen alongside a failed non-UI test.
- Published the December 24 captures with the new rule. The main gallery opened in Chrome with
  the six Clients captures marked as new.
- A real `tests/run.sh gallery` run took 328 s. Its tests passed, the main gallery updated, and
  only the six Clients captures were marked. They matched the December 24 captures exactly.
- Lint and the Rust gallery tests passed.
