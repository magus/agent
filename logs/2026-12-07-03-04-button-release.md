# button-release

## Context

Noah wants the Mac buttons to settle softly when released.

## Decisions

Use the requested cubic Bézier (0.2, 0.8, 0, 1) over 400 ms for control release.

## Changes

The button grows immediately on press and uses the shared release curve to return to rest.
Reduce Motion keeps the existing dimming feedback.

## Verification

- Type-checked the staged style and curve against the committed Welcome screen.
- Built the signed Mac app and exercised press and release on the separate tests desktop.
- The Bézier reaches 85.9% at 100 ms and 96.7% at 200 ms.
