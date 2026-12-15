# Polish the Agent app icon

## Context

Noah approved the polished SVG for Mac and iPhone. The earlier icon had a visible ring
where Agent’s face met the arms. The Welcome render shades them as one surface.

## Decisions

- Use the approved square artwork in the shared Icon Composer document. Keep the icon
  change independent of the Welcome animation.

## Changes

- Replaced `assets/Agent.icon/Assets/agent-icon-square.svg` with the approved artwork.
  One gradient now spans the face and arms. The antenna shadow blends into the neck,
  the reflections are softer and the tile has a fine light edge.
- Regenerated the matching PNG with `python3 packaging/apple/render_icon.py`.

## Verification

- The 10,368-byte SVG matches the approved file. The opaque 1024 × 1024 PNG matches a
  fresh export byte for byte. Both packaged icons changed.
- The first check timed out while the older Mac app was running. A second run of
  `python3 packaging/apple/install_review_apps.py --debug-tools` verified the MacBook app,
  its desktop helper and Agent Manual.
- Built and verified the signed iPhone app. Its icon matches the simulator export.
  The physical phone still needs the new build to show this change.
