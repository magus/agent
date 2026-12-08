# Isolated workspace service for UI tests

## Context

The Welcome test owned the code for starting a workspace service in temporary storage.

## Decisions

Keep the choice of which reply to drop beside the test that exercises the failure.

## Changes

Extract service startup and endpoint registration into a shared gallery helper. Welcome uses
the helper to drop the first membership reply so Retry can reach the same running service.

## Verification

The existing Mac and iPhone gallery checks exercised the Welcome retry with this helper.
