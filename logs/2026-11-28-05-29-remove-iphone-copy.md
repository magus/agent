# Remove direct iPhone file copies

## Context

Incoming file copies depended on an awake phone and wrote into private app storage.

## Decisions

Remove the iPhone transfer endpoint now. The workspace-files plan covers downloading from
the service when the phone is ready.

## Changes

Exclude the transfer protocol and handler from iOS and stop advertising the copy tool.
Keep the listener needed during device pairing. Preserve previously transferred files.

## Verification

- Checked the staged source independently for the physical iPhone Rust target.
- The working tree built a signed simulator app and passed all 83 host library tests,
  including large peer transfers and workspace copy isolation.
- Removed the uncommitted iPhone tool-enrollment entry and activation path from the pending
  workspace implementation. These edits accompany that work; the staged removal stands alone.
