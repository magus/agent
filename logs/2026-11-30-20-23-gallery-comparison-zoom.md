# gallery-comparison-zoom

## Context

A one-pixel change was difficult to find in three scaled screenshots.

## Decisions

- Close returns to the current screenshot. Removed the duplicate View in flow action.

- Clicking a changed screenshot opens its comparison. Keep the target within the image bounds.

- Keep the approved PNGs in Git. Compute differences when the test runs and let the browser
  display them. Keep one viewport so a reviewer can switch images at the same position.

## Changes

- Fit the full capture to a viewport-sized dialog. Before and After sit above the image corners.
- Show the percentage changed beside Diff. Markers start visible and can be switched off.

- Added a draggable Before/After split and a Diff toggle. Neighboring changed tiles form one
  outlined region, with a minimum marker size so a single changed pixel is visible at Fit.

## Verification

- At 390 and 1440 CSS pixels wide, clicking the demo image opened its comparison. The button
  matched the image bounds within half a CSS pixel.

- The deliberate failure removes the Sign out button and changes one distant pixel.
  The comparator reported two regions and 7,045 changed pixels in an 880 × 770 image.
  The viewer showed 1.04% changed.
- At both widths, the dialog filled the browser and the full image fit. Verified both labels,
  markers on and off, Diff, the close icon, and dragging back from each slider endpoint.
