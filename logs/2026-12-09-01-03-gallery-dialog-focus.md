# Remove the gallery dialog edge highlight

## Context

Opening a comparison could draw a clipped blue outline around the entire browser viewport.

## Decisions

- Let the native modal focus a control. Keep the dialog container free of an outline.
- Check focus restoration on Escape. The first browser check missed the interval before keyup.

## Changes

- Remove the extra focus call after opening and scope the outline change to the dialog.

## Verification

- In Chrome, both mouse and keyboard entry focused a button and the dialog had no outline.
  Tab moved visible focus to a control and Escape closed the comparison.
- The viewer build and both layout tests passed. Rebuilt the current and partial-preview viewers.
- Holding Escape reproduced focus on the full-screen canvas until keyup. Dialog cleanup now
  transfers restored canvas focus to Fit all before paint. Chrome confirmed Fit all had focus
  on both keydown and keyup.
