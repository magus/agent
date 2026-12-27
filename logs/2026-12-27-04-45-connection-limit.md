# Remove the eight-connection limit

## Context

The workspace service and each Mac's device listener handled eight connections at a time and
silently dropped the rest. The number was hardcoded in `3c1bbeb` on November 10 with no recorded
reason. Noah asked to remove it. The proposed hosted service keeps a connection open for each Mac,
so eight Macs would have used every slot.

## Decisions

- Remove the limit instead of raising it. A connection that sends nothing still closes after ten
  seconds.
- Limits for a public service belong with the move to public hosting. The service is currently
  reachable only over Tailscale.

## Changes

- `device_connection.rs` accepts every connection. If the system cannot start a thread for one, it
  drops that connection and keeps listening.
- Added a test that opens 32 idle connections, then makes a workspace call.

## Verification

- The new test failed with the limit in place and passes without it.
- All 89 device and service tests that run outside the VM passed. The app and service were not
  rebuilt or installed, and the VM UI tests were not run.
- `tests/lint/run.sh` passed.

## Follow-ups

- Install the new build on the Mac mini. Its service still has the limit.
- Before public hosting, replace the thread per connection and set limits for untrusted callers.
  macOS lets a background program open 256 files by default, so that is the next ceiling.
