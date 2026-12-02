# Record disabled Send button on iPhone

## Context

A user typed `hello test` in a new iPhone conversation. Send stayed gray.
The screen said Agent could answer without a device set up to run commands.

## Decisions

- Track the fix for later as requested. The screenshot does not identify the cause.

## Changes

- Added the reported steps and the expected iPhone UI test to `TODO.md`.

## Verification

- Read the Send button condition and searched the tests. The draft test checks saved text.
  I found no iPhone UI test that types and sends the first message in this state.
