# Delete tool results after a day

## Context

Step 1c of the [workspace clients plan](../docs/plans/workspace-clients/README.md#build-order). The Mac and
the workspace service saved every tool call, with its output and screenshot, and never deleted them.
The service moves to a public server in step 2. The planning is in the
[earlier log](2026-12-28-06-56-saved-call-cleanup.md).

## Decisions

- One cleanup covers both places. It runs when Agent or the service starts, then every hour.
- A finished call older than a day becomes a small record with only how it ended. The command or pasted
  text goes too, since it can be as private as the output.
- Repeating or checking an old call returns how it ended and says the result was deleted. Nothing runs.
- A call without a saved result is left alone, since it may still be running. It has no output or
  screenshot, but it does keep its command.
- The Mac now saves screenshots in `tool_calls/`, beside the calls. The cleanup only looks there, so older
  screenshots elsewhere in Agent's folder are not touched.
- Chat history keeps its own screenshots in the conversation. This change does not affect them.

## Changes

- Added `src/agent/devices/tool_call/old_results.rs`, which finds and shrinks old calls. Agent starts it
  with its connection to the service, and the service starts it for every workspace folder.
- Repeating, checking or cancelling an old call returns its small record.
- The desktop helper saves screenshots in `tool_calls/`.
- Marked step 1c as done in the plan and updated the service, device and helper docs.

## Verification

- Tests cover a day-old, a recent and an unfinished call, a leftover temporary file, an unreadable file,
  and a command and copy repeated through a workspace. `tests/run.sh non-ui` passed on its first run.
  A later fix lets each folder fail on its own. The related tests and the lint passed after it.
- Live on December 28: made a command and a screenshot call through the mini, set their files back 25
  hours on both Macs, and restarted Agent and the service. The command text, output and screenshot were
  gone from both. Repeating both calls returned the deleted message, and the command had run once.
- The first cleanup also shrank the older step 1 test calls: 70 on the MacBook and 108 on the mini.
- The MacBook app, Agent Manual and the service on the mini run this build. Nothing was running on the
  service before its restart. The previous service program is kept as `agent.previous`. The Agent app on
  the mini is still on an older build.
