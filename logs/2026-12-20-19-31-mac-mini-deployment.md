# Mac mini deployment instructions

## Context

The review installer updates the MacBook and iPhone apps. The Mac mini still ran an older
workspace service. Its deployment guide also left the Google account for SSH checks unclear.

## Decisions

- Check the mini when a client needs new service behavior. Check for active work before a restart.
- Noah approved recurring Tailscale SSH checks for the mini with the designated account in Chrome.
  Ask for help if that account is unavailable or sign-in requires a personal challenge.

## Changes

Recorded the service check and standing SSH approval in `AGENTS.md`. Linked the Mac deployment
guide to that instruction so there is one account to check.

## Verification

Verified the account and connected to the mini. After the service update, checked the running
executable and opened Devices from the MacBook against the live service.
