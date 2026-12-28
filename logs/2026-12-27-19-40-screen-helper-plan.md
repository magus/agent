# Plan a private connection to the screen helper

## Context

Noah asked whether the desktop helper and the code that runs device tools should be one program, and
for a clearer account of the helper’s security gap. The helper takes requests on a socket file, so any
program running as the same Mac user can use Agent’s screen and keyboard permissions.

## Plan

Start step 1b of the [workspace clients plan](../docs/plans/workspace-clients/README.md#build-order)
after step 1 is finished and committed.

## Decisions

- Keep only screen control in a separate helper. The connection, shell and copy stay in Agent.app.
  Noah approved this on December 27, 2026.
- Agent.app starts the helper and talks to it over its standard input and output. That removes the
  socket file. Agent.app already runs shell commands this way.
- This replaces an earlier suggestion to merge the helper into Agent.app. Merging closes the gap too,
  but a crash in screen control would also end the connection and running commands.
- One helper for every device action was also considered. It has the same drawback. It would suit
  tools that keep working while Agent.app is closed, which the plan does not include.

## Changes

- Added step 1b and its checks to the workspace clients plan. The later checks moved down by three.

## Verification

- An unrelated Python program sent the socket an empty request. The helper’s reply came from past its
  permission check, so it accepts requests from other programs. No input was sent.
- A copy of the helper started outside Agent reported neither permission. In `--stdio` mode it
  answered two requests and exited when its input closed.
- Not tested: Agent.app starting the helper this way, or real clicks and screenshots through it.
