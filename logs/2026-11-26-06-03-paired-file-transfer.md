# Copy files between paired devices

## Context

The CLI and the model needed to copy files over the existing paired connection, including app
bundles larger than a device message.

## Decisions

- Relay bytes through the caller. Each endpoint checks the caller's directional device grant.
  The model also needs each execution device enabled in its conversation.
- Stage the destination on its own volume, verify SHA-256, then publish with an atomic rename.
  The central service and iPhone expose a transfers folder. Their staging area is outside it.

## Changes

- Added upload, download, and device-to-device copy to the TLS service. The relay uses 256 KiB
  chunks. The receiver checks its free-space reserve before accepting and while writing.
- Copied trees preserve regular files, directories, internal symbolic links, and permission bits.
  Each receipt reports the path, byte size, regular file count, and SHA-256.
- Added the --copy CLI and the model's copy tool. Model transfers appear as expandable chat rows
  with source, destination, status, and outcome. Interrupted model calls stay in history.
- A paired iPhone restores its listener while Agent runs and can issue an invitation for incoming
  transfers. The file transfer plan documents the request format and limits.

## Verification

- Three independently paired TLS endpoints on loopback uploaded, relayed, and downloaded a
  directory with a 65 MiB executable. Each destination matched the original hash and mode.
- All 69 Rust tests passed, including CLI socket dispatch, model success and refusal in saved chat
  history, preserved symbolic links, overwrite refusal, invalid hash cleanup, and disk reserve.
- The Mac chat test opened a transfer row and read its result. The iPhone Simulator app built.
  Transfer verification used local TLS peers. A physical iPhone transfer was not exercised.
- The signed Mac app listed --copy in its CLI help. All ten Mac chat checks passed on an isolated
  rerun. An earlier run failed the Find check. Rust formatting and Clippy passed.
