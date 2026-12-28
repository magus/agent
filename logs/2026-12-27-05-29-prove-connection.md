# Prove the client connection on the Mac mini

## Context

Step 1 of the [workspace clients plan](../docs/plans/workspace-clients/README.md#build-order). Claude
Code and Codex should run tools on the MacBook through the mini, while the service never connects to
the MacBook. Noah approved the design and the tool API on December 27, 2026.

## Decisions

- A Mac with Tool access dials the service’s existing port, 47322, and proves its existing key. The
  connection then becomes a WebSocket that stays open. Commands, screenshots and copies share it.
- Outside apps and Agent’s own chats use the same six tools: state, shell, computer, copy, check and
  cancel. The [plan](../docs/plans/workspace-clients/README.md#use-a-workspaces-devices) holds the API.
- The caller makes a `handle` for each call. The service and the Mac both save the call before it
  runs, so sending it again returns the same work. MCP has no such key of its own.
- `wait_ms` stops at 50 seconds. A longer command returns its output so far, and `check` waits for
  the rest. This replaces streaming progress.
- A command keeps running if Claude Code or Codex disconnects.
- `tokio-tungstenite` for the WebSocket and `axum` for HTTP, in the macOS build only. No MCP library:
  the server answers five small JSON messages.
- A command is sent to its Mac once, right away. After a drop the service only asks about it. If the
  Mac has no record of it, nothing ran and nothing will.
- A copy moves one piece at a time, up to 1 MiB, so it cannot hold up a command for long.
- A click, key press or paste that ends in an error is `interrupted`. Agent’s desktop service does not
  say whether it had already sent the input.
- `test_client.json` on the mini holds the test token’s hash, one workspace and one device. The token
  itself is only in the MacBook’s Keychain, as `com.iamnoah.agent.test-client`. Step 3 removes both.

## Changes

- Macs hold the connection from launch and reconnect after 1 to 15 seconds. Losing Tool access closes it.
- The service no longer connects to devices. Its discovery and status loops, saved device addresses
  and the old transfer connection are gone.
- The service offers MCP at `127.0.0.1:47323`. `tailscale serve` on the mini adds HTTPS inside the
  tailnet. It refuses requests from web pages.
- Shell output keeps the last 20,000 characters of each stream. It kept the first 1 MiB before.
- A command ends when its shell ends. Before, a background process it left behind could keep the call
  running past its time limit.
- Updated the plan, [central service](../docs/central-service.md) and
  [device tools](../src/agent/devices/README.md) docs.

## Verification

`tests/run.sh non-ui` passed. The library tests cover a dropped connection during a command, an
offline Mac, revoked access, cancelling, one caller using another’s handle, and copies. Three of them
fail when the run-once check is removed.

A second Claude reviewed the code and found seven bugs. The worst: after a drop, `cancel` could say a
command never arrived, and the command then ran. All seven are fixed, and the reviewer’s failing tests
now pass. In one of them, 200 commands each ran once while the connection kept dropping.

Live, from the MacBook through the mini, on December 27, 2026:

| Call              | Median time | With incoming connections blocked |
| ----------------- | ----------- | --------------------------------- |
| state             | 53 ms       | 56 ms                             |
| shell, `true`     | 133 ms      | 138 ms                            |
| computer, capture | 722 ms      | 837 ms                            |
| copy, 1 KB        | 247 ms      | 244 ms                            |
| copy, 10 MB       | 4.1 s       | 4.1 s                             |
| copy, 100 MB      | 43.7 s      | 39.3 s                            |

- The block used `tailscale set --shields-up`. The mini could reach the MacBook’s two served ports
  before and after, and neither during. The service’s only device connection was opened by the MacBook.
- The copies went from the MacBook to the mini and back, since the token allows one Mac. The network
  alone carries about 9 MB/s each way, so copying runs at about half the possible speed.
- These times are from the first build. The final build was similar. The offline, access, idle and
  token checks below also ran on the first build.
- Restarted the service during a 12-second command, still blocked. The MacBook was back 1.4 seconds
  later. Sending the same call again returned the result, and the command ran once.
- Quit Agent. State showed the Mac offline and nothing ran. After reopening it, the same handle ran once.
- Turned off Tool access in Devices. The connection closed, the Mac left the device list and nothing ran.
- One connection stayed up for over 10 minutes with Agent in the background and no calls.
- A wrong token and a removed token file both gave 401. A request from a web page gave 403.
- Codex 0.144.1 ran state, shell, computer and copy, still blocked. It allows 300 seconds per call and
  does not resend a call after a dropped connection.
- On December 28, Claude Code 2.1.358 ran the same four calls, still blocked. Each completed the first
  time. As Claude Code saw them, state took 160 ms, shell 130 ms, computer 1.3 s and a 17-byte copy
  168 ms. The copied file matched.
- Not measured for Claude Code: how long it waits for a reply, and whether it resends after a drop. Its
  documentation says a reply must start within 60 seconds, and that it resends only calls marked safe
  to repeat.
- Claude Code skips a connection named `workspace`, because it reserves that name. The plan’s setup
  command uses `agent`, which is not on the reserved list in its documentation.
- The MacBook app, Agent Manual and the mini’s service run the same final code. The mini’s running
  program matches the MacBook build’s signature. The earlier service program is kept beside it as
  `agent.previous`. No physical iPhone was updated.

## Follow-ups

- Saved calls and screenshots are never deleted, on the Mac or the service. The tests left screenshots
  of the MacBook’s desktop in both places.
- The desktop service could say whether it sent the input before an error.
- Remove direct Mac-to-Mac pairing and discovery. No current screen starts them.
