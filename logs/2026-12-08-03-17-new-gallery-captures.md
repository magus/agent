# New gallery captures

## Context

A first capture appeared as a changed image with a missing reference.

## Decisions

- Label a current image with no reference “New” and use green for its review markers.
- Keep one review order for new images and changes so the numbers match across views.

## Changes

- Update the gallery board, picker, comparison view, and comparator output.

## Verification

- Rebuilt the Save key gallery. TypeScript and both board layout tests passed.
- A sandboxed browser checked “New 1” and “Change 2” on a mixed-platform board,
  opened the new capture, and navigated to a change and a failed capture.
