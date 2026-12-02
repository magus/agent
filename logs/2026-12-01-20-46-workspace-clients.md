# Workspace tools for external agents

## Context

Plan workspace sharing for a prototype with a few devices and optional built-in conversations.

## Decisions

- Pair clients directly to named workspace entries with independent device selections.
- Create entries using the plus icon. Show the centered instruction only when the list is empty.
- Keep client identity and last use in the administrative list. State reports workspace devices.

## Changes

- Linked the plan as the first feature in TODO.md.
- Renamed the [workspace clients plan](../docs/plans/workspace-clients/README.md) and removed the
  superseded tool groups and local naming flow. Retained the pairing and access checks.

## Verification

- Checked the new plan path, client creation copy, CLI examples, and state response fields.
