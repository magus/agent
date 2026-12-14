# tart-network-startup

## Context

Six benchmark runs failed to create a host-only network. Check whether the current
VM still needs work on startup or intermittent captures before closing both TODOs.

## Decisions

- Treat the startup failure as a risk during sustained benchmarking. Wait at least
  65 seconds after the last failure before retrying. A short retry failed in both
  clusters. The timing is a recommendation, not a guaranteed recovery time.
- Keep the network mode, simulator checks and screenshot comparisons unchanged.
  Reopen the capture issue if it recurs on the prepared VM.

## Changes

Removed the two TODOs and added recovery instructions to the [test guide](../docs/tests/tests.md).

## Verification

- Matched the six Tart 2.42.0 failures to macOS 26.6.2 logs on December 13, Pacific time.
  Filter the `com.apple.NetworkSharing` subsystem for `InternetSharing` and group
  `netrbCreateNetwork`, `mis_network_start` and `mis_network_stop` events by process ID.
  Both affected processes recorded 64 successful creations, 64 starts and 64 stops
  before reporting `netrbCreateNetwork: mis_network_fill_default_options, err -1`.
  This suggests a per-process limit. The logs do not identify the exhausted resource.
- Process 5002 rejected four requests through 14:34:43.506 and exited at 14:35:43.654.
  Process 73755 rejected two through 17:51:58.858 and exited at 17:52:59.008.
  The next requests succeeded with new processes at 14:37:20 and 18:26:03.
  No service restart or network change was needed for recovery.
- The last two commands failed after 14.73 and 14.34 seconds. VM work stopped in
  four seconds. Local tests finished, but UI tests and review installs never started.
  Both clones were removed. The runner requires a new invocation.
- Reviewed ten subsequent full rounds using `agent-gallery-ready` from 18:33 to 20:37.
  Each passed 110 local Rust tests and 19 comparisons per platform. No capture mismatch,
  prolonged XCTest wait or network failure recurred. Four rounds shared one invocation.
  See the [original measurements](2026-12-13-01-10-xctest-profile.md).
