# iPhone sheet capture consistency

## Context

Six of eight full runs differed on the top edge of the iPhone Join workspace sheet. The host
desktop also needs to stay responsive during Mac VM and iPhone Simulator tests.

## Decisions

- Keep the desktop check. The two-core limit applies to the Mac guest. The MacBook still runs
  Simulator, Xcode, and Rust tests. A slow host window query does not identify its cause.
- Use one capture and one reference per state. The user rejected accepting alternate renderings.

## Changes

Both previews replace a focused text field and dismiss its keyboard. The iPhone UI test now
presses Home in the disposable simulator, brings the same app back to the foreground, and
captures the settled sheet. It continues the flow from that preview. Product code, references,
and comparison settings stay the same.

## Verification

- Wrapping five seconds of sleep in the desktop guard took 5.05 seconds, 0.02 seconds of user
  CPU, and 0.01 seconds of system CPU. This measures the wrapper and child.
- Native fitted sizing put the sheet too high with the keyboard open. A custom detent changed
  all ten Join workspace captures. Keeping the toast window attached broke the splash window
  count check. The 824-pixel key difference still occurred with the persistent toast window
  and with a stable loading-state height.
- The saved key capture and the approved key-failure capture have identical pixels across the
  entire 1,170-pixel row at y=1768. With the current comparator, the two key renderings each
  passed against their own reference. Changing one pixel to red on the edge or inside the
  form failed against both. This was an isolated trial with a copy of the gallery.
- Review captures and full experiment output are under
  `.scratch/2026-12-10-20-20-sheet-consistency/`.

- Rounding the sheet height displaced content in eight captures. Discarded that experiment.
- Four fresh iPhone runs and four consecutive full-suite runs passed with the foreground step.
  Compared the entire decoded invite and key images from all eight runs. Each preview had
  zero changed pixels across runs. Full runs took 83, 83, 80, and 85 seconds. The final run
  published the gallery and verified both local apps. Peak host response was 93.5 ms.
- Gallery freshness, repository lint, and git diff whitespace checks passed.
- Four more full runs took 79, 80, 82, and 97 seconds. Both previews had zero changed pixels
  against the previous batch in all four. The first three full suites passed. On the fourth,
  both galleries passed and the Rust workspace isolation test failed at line 257.
- The saved job from the fourth run recorded a timeout with no exit code. The isolation test
  gave the login shell five seconds. It now allows 30 seconds and checks both completion and
  exact stdout. A six-second delay in a temporary login profile passed in the focused test.
- After that change, four consecutive full suites passed in 78, 78, 80, and 82 seconds.
  Both decoded previews matched the previous batch exactly in every run. Lint and gallery
  freshness passed. Both review apps were verified.
