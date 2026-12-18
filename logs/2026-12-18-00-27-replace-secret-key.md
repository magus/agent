# Confirm the saved replacement key

## Context

An Admin needs time to save the proposed key before invalidating the old one.

## Decisions

Use screen 02’s three-second delay and two presses in the existing warning dialog.

## Changes

Update the workspace plan and interactive wireframe.

## Verification

Node syntax and diff checks passed. A Node simulation checked both platform layouts with a
substitute timer. It verified the delay, acknowledgment, cancellation, reopening, replacement,
and the creation button. No browser or native app tests ran.

## Follow-ups

Implement screen 06 in the apps and preserve pending requests in the service.
