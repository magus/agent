# Identify the shared Agent sign-in

## Context

Noah asked which devices need a ChatGPT sign-in and which duplicate Agent connection to keep.

## Decisions

Use each connection's client ID to identify it independently of list order.

## Changes

Identified the cleanup target. Left both account settings in place.

## Verification

The MacBook's selected mini service reported the client ID ending in PVjytS. ChatGPT linked
that ID to the November 8 connection. The November 6 connection ends in RUee3k.
