# Open desktop permissions from chat

## Context

The Mac and the model already receive the missing permission names. Opening a privacy pane alone
does not request access. The model needed a way to offer setup on the correct Mac.

## Decisions

- Keep Request Access separate from Open Settings. A previous test showed that performing both
  on one click opened duplicate UI. Keep startup, discovery, and chat free of permission prompts.
- Tie the button to an enabled device ID so opening a shared chat elsewhere names the right Mac.

## Changes

- Added the show_desktop_permissions tool. Its saved chat entry opens Agent's Desktop Permissions
  window when clicked on the target Mac.
- The window now distinguishes checking, enabled, and off. A user can request the selected grant
  through the bundled helper or go straight to System Settings.
- Documented Apple's request flow and how to add Agent.app manually if the pane omits it.

## Verification

- All 64 Rust tests passed. The model loop test checks the tool result for an unknown host and the
  saved chat entry for an enabled host.
- All nine Mac chat checks passed. The new case opened the permission window from its chat button.
  The desktop helper type-checked with the local macOS SDK.
- Checked Apple's accessibility permission instructions and the SDK's CGWindow.h. The SDK directs
  callers to CGRequestScreenCaptureAccess when preflight returns false. The November 7 signed-app
  test observed an Accessibility prompt naming Agent.app.

## Follow-ups

- First-request list appearance on a fresh Mac remains in TODO. This Mac has existing grants.
