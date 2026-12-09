# Show the visible share of each capture

## Context

Equal emphasis on Before and After made it hard to tell which capture occupied more of the view.

## Decisions

- Keep the two labels short. Use mirrored half-filled icons and give the larger side more opacity.
- Keep the original dark button fill and fade to 25% for the hidden side.
- Use shadcn Button variants for Diff and Markers. Place an eye or crossed-out eye before each label to
  show its state without adding text.
- Use the visible part of the image when zoomed. Hide both buttons in Diff mode.
- Align Diff and Markers with the left edge of the image above Before and After. Put the change
  percentage on a muted line immediately below the toggles. Leave 16 px between the metadata
  and the comparison labels.
- Extend a thin guide from each label to the divider. Leave a small gap at the split.
- Use orange for the Before guide, icon, and text and blue for After.

## Changes

- Update the comparison labels together as the divider or viewport moves.

## Verification

- Chrome verified equal emphasis at center, opposite emphasis at both ends, and hidden labels
  in Diff mode. Both toggles worked independently. A drag and a zoomed viewport updated opacity. The build and layout tests passed.
