# default-workspace-names

## Context

Each workspace needs a readable name from the moment it is created.

## Decisions

Use the workspace UUID to choose an adjective and a noun. An older workspace with a missing or
blank name then gets the same default each time the service loads it.

## Changes

Store the generated name at creation. On load, fill in missing names and preserve assigned names.

## Verification

The focused Rust service test passed. It checks the saved name, reloads a record missing that
field, and confirms an explicitly assigned name survives a reload.
