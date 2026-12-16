# single-line-toasts

## Context

A long error wrapped to two lines on iPhone. Noah wants toasts to grow wider before
shrinking any text, stay on one line, and show extreme cases in the gallery.

## Decisions

The first pass left 64 points on each side of an iPhone toast and allowed text to shrink
to 70%. Use 16-point margins and try the natural text size first. Limit shrinking to 15%
before truncating. Keep the full message for VoiceOver. Cap the whole Mac toast at
400 points so a wide window cannot stretch a message across the screen.

## Changes

- Let `ToastHost` use the safe area with 16 points of space on each side. At 390 points,
  an iPhone toast can now grow to 358 points instead of 262.
- Keep `ToastView` on one line. The `single_line_toast` test compares the same message
  at its natural width and at 160 points.
- Keep Styles separate from Message widths. Styles shows each `ToastPresenter.Kind`
  with its case name. A single truncated message hid the change in text size. Compare
  the same Lorem ipsum text at regular and narrow widths, then show a longer message
  at the regular width to demonstrate truncation. Use the actual capture width per device.
- Render the shared SwiftUI view in XCTest. Use the same comparison and publishing steps
  as the app screenshots. Keep placement and dismissal checks in the running app.

## Verification

- “Failed to create workspace” wrapped before the fix. The same test passed after the
  change. It also checks the Mac width limit at 264, 432, 520 and 1,000 points. Lint passed.
- Verified Agent and `desktop_service` on the MacBook and Agent on Agent Manual.
- Restoring centered text fixed four small differences in the Secret key captures.
  All 117 non-UI tests and 13 UI tests passed. The gallery check passed with 42 captures.
- Checked both Styles captures for “success” and “error”. Both Message widths captures
  show the same text at full and reduced size, then a longer line ending in an ellipsis.
- `tests/run.sh` failed the screenshot comparison. The four new Toast captures need initial
  references. The working tree also has 24 pending Welcome and Join differences.

## Follow-ups

Ask Noah to approve the four Toast captures before saving them as references.
