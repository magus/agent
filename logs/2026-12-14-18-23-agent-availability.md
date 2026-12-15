# Agent availability

## Context

The Mac mini needed a user session to serve the iPhone. Noah wants remote hosting tracked as
a fix in TODO and the existing central service plan. Mac startup should prevent accidental
loss of access to that Mac.

## Decisions

- Target 99.99% availability for the central service independently of every personal device.
- Track Agent.app login, reconnection and desktop access separately in the Mac startup plan.

## Changes

- Put [remote hosting](../docs/central-service.md#availability) first under fixes in
  [TODO](../TODO.md). Test iPhone conversations with all Macs off. Record recovery and
  monitoring requirements in the existing plan.
- Clarified [Mac startup](../docs/plans/mac-startup/README.md). Verify reconnection after
  network loss, sleep and helper failure while respecting a deliberate quit or sign-out.

## Verification

- Checked the current plans. The service plan described dedicated hosting as optional.
  The Mac startup plan included a check of the central service before login.
- Verified the links in both directions and the availability heading. `git diff --check`
  passed. This records planned work only. Hosting and startup behavior are unchanged.
