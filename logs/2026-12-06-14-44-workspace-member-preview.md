# workspace member preview

## Context

Show what a returning member sees when their device lacks Admin access.

## Decisions

- Keep the workspace switcher. Reuse the device row for the local name, connection status,
  and granted Tool badge. Only Macs can have Tool access.

## Changes

- Add direct Workspace previews for Tool-only and neither-role membership.

## Verification

- Opened and reloaded the Mac Tool-only and neither-role URLs and the iPhone neither-role URL.
  Checked the name, status, badges, and absence of editing controls in each.
- Switched to an Admin workspace and back. Browser history restored the selected preview.
  Switching to iPhone and back preserved the Mac grant.
- Removed Admin from a renamed Mac on Devices. Workspace showed its new name and Tool badge.
