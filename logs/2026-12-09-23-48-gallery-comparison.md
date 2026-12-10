# gallery-comparison

## Context

Tall screenshots squeezed the comparison controls and color guides on phones.
The divider only accepted touch drags on its handle.

## Decisions

- Keep the controls outside the zoomable image. Use one finger for comparison and two for navigation.

## Changes

- Keep the platform in its own badge at every zoom. A highlight shows its number in the overview
  and its status and number in the detailed view. Both labels sit immediately right of the platform badge.
- Expand numbered badges at canvas scale 0.36. Show the same review status beside the comparison title.
- Give the comparison its own canvas and draw the guides across the full screenshot width.
- Restore the original Before and After buttons at the image edges, above the color guides.
  Left-align Diff and Markers below the header and remove the extra toolbar border.
- Restore eight pixels of divider travel beyond each image edge. Keep the line and handle visible
  while the screenshot and guide stop at the edge.
- Include the viewer script hash in its URL so a rebuild changes the browser cache key.

## Verification

- Checked the published Tailscale URL in phone-sized WebKit. The script matched the local build.
  Measured the highlighted badge at overview and detail zoom. It stayed to the right of its
  platform badge with their vertical centers aligned.
- Measured the button and guide positions on the live URL in phone-sized WebKit. Both buttons
  aligned with the image edges, four pixels above the guides.
- Verified the compact and expanded labels on either side of 0.36 in the live viewer.
  Changed captures had an amber Change label at the same font size as New.
- Verified the line and handle positions during overshoot and after release on both sides in
  WebKit and Chrome against the live gallery.
- The viewer build and its two layout tests passed.
- At phone size, WebKit and Chrome reached both split endpoints from a drag near the top of
  the image. Keyboard changes, Diff, returning to fit, and zoom with a fixed header passed.
  Chrome also received a two-finger pinch. Physical iPhone gestures still need review.
- The gallery freshness check reports stale app screenshots. The viewer build reused those images.
