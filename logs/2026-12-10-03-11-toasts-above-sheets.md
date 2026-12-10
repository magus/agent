# toasts-above-sheets

## Context

A native sheet could cover a toast drawn in the main window. Showing the toast inside the sheet
also moved it away from its usual position.

## Decisions

Keep one toast presenter per app window so opening a sheet preserves the toast position.

## Changes

- On iPhone, show the toast in an overlay window that accepts touches within the toast.
- On Mac, show it in a nonactivating panel so the sheet keeps keyboard focus.
- Capture the Mac window region when a sheet or toast is present so both appear in the gallery.

## Verification

- The iPhone Join test passed with the lookup failure toast visible.
- The Mac gallery run produced captures and reported snapshot differences.
