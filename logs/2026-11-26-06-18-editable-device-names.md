# Rename registered devices

## Context

Agent could rename itself, but registered peers always appeared under their reported names.

## Decisions

- Save an optional display name with the peer's certificate on the registering device. Keep the
  current reported name separately so clearing an override picks up later changes from the peer.

## Changes

- Select a registered device's name in Devices to edit it. Save, cancel, or restore the reported
  name. The native form keeps edits while it polls device status.
- Applied saved names in the device list, chat pickers, and CLI name lookup. Full certificate IDs
  still resolve if a name is ambiguous. Added rename_peer to the native bridge and local CLI.
- Kept the new field optional for existing registrations.

## Verification

- All 70 Rust tests passed. The pairing test checked the initial name, rename, CLI lookup, grants,
  pairing refresh, persisted state, chat labels, and reset after the peer changed its reported name.
- All eleven Mac chat checks passed. The native Devices test opened the editor, typed a new name,
  saved it, and restored the reported name. The iPhone Simulator app built with the same editor.
- Rust formatting and Clippy passed.
