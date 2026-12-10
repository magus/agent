# mobile-gallery-focus

## Context

The portrait overview stacked flows and shrank the captures until they were hard to read.

## Decisions

- Use the desktop board arrangement at every viewport size.
- Open a phone-sized view on its first review item, falling back to the first capture.

## Changes

- Place the selected mobile frame 16 px below the toolbar. Include the state heading when
  framing its first capture. Fit all shows the whole board.
- Keep the board and selection when the viewport rotates.

## Verification

- The viewer build and both layout tests passed.
- Headless Chrome opened on the first change at 390 px and the overview at 1280 px.
  Fit all returned to the overview on mobile. At 390 px the heading text started 23 px below the toolbar.
- The gallery freshness check reported stale app captures. This viewer change reused those images.
