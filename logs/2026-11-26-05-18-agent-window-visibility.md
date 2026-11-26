# Agent error presentation

## Context

The user opened two copies of Agent. The second showed a blank window. A newer build showed a
device service error in a small footer. The user requested a readable overlay for general
errors and inline errors for the conversation that caused them.

## Decisions

- Show a dismissible red toast above the current screen without changing its layout.
- Store conversation errors by service and conversation ID, including asynchronous failures.
- Keep the switch action when a second Mac copy finds the working app.

## Changes

- Added a shared toast for startup, service, account, device, and settings errors.
- Show conversation action failures in the transcript. Keep pending delivery errors beside
  the outgoing message.
- Rebuilt and signed the local Mac app.

## Verification

- Checked the duplicate launch in two running app bundles and used Switch to Agent.
- Captured a multiline toast with no selected conversation in the production chat view.
- The Mac UI checks verified startup, connection and service errors, and an error that stays
  with its original chat when switching conversations. The Find-after-close test missed focus
  once and passed on the full rerun.
