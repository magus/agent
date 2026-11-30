# Clean up Apple test migration leftovers

## Context

The retired simulator proof had its own app entry point. Check its callers and the old test layout.

## Decisions

- Remove obsolete paths after a replacement works. Keep pairing through the Devices screen.

## Changes

- Remove the unused chat-model pairing method, move the live draft check beside the other Cargo
  scenarios, and put the renderer test command directly in its only caller.

## Verification

- No current commands or tests reference the retired proof.
- All 104 Cargo tests passed, including the regular simulator app and the relocated draft check.
  Formatting, Clippy with warnings denied, and the diff whitespace check passed.
