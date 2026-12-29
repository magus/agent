# Give the screen helper a private connection

## Context

Step 1b of the [workspace clients plan](../docs/plans/workspace-clients/README.md#build-order). The
helper that takes screenshots and clicks listened on a socket file, `agent.sock`. Any program running
as the same Mac user could use it to borrow Agent’s screen and keyboard permissions. The reasons for
keeping a separate helper are in the [planning log](2026-12-27-19-40-screen-helper-plan.md).

## Decisions

- Agent makes an unnamed pair of connected sockets and gives one end to the helper as its input and
  output. Unlike a plain pipe, this can time out, so a stuck helper cannot hold up later actions.
- The helper starts for the first screen action, and again for the next action after it stops. This
  replaces the restart timer and the cleanup of leftover helpers in the Mac app.
- A helper that does not answer is stopped, so a late answer cannot reach the next action.
- Actions queue inside Agent. One that is cancelled while it waits is never sent.
- The deploy tool no longer checks desktop permissions on the other Mac. It used the socket for that,
  and macOS shows Agent’s permissions only to Agent. It checks that Agent stays open for ten seconds
  and that the helper starts. Builds with the same signing identity keep their permissions.

## Changes

- Added `src/agent/devices/tool_store/desktop_helper.rs`, which starts the helper and talks to it.
- Removed `local_socket.swift`, `DesktopService.swift`, `DesktopRestartDelay.swift` and the helper’s
  `--serve` and `--send` modes.
- `packaging/macos/deploy.rs` and `install_review_apps.py` no longer expect a helper at launch.
- Updated the desktop service, Mac packaging and startup docs.

## Verification

- `tests/run.sh non-ui` and the lint passed. With a stand-in helper, a crash during a click lost only
  the click. A running command finished, and the next screenshot started a new helper.
- Live on the MacBook through the mini, December 28: no helper ran until the first screenshot. Five
  screenshots took 0.7 to 0.9 seconds, about the same as before. After the helper was killed during a
  command, the command finished and the next screenshot worked. No helper was left after Agent quit or
  was forced to quit.
- The helper holds no socket with a path. A copy started from another program was refused for lack of
  permission. The old `agent.sock` file on the MacBook no longer answered, and was deleted.
- The MacBook app and Agent Manual run this build. The workspace service did not change. The Agent app
  on the mini is still on an older build, whose socket folder is gone, so nothing can reach it for now.
- Click, type, paste and drag worked through the mini in a blank TextEdit file on the MacBook. The saved
  file held the typed and pasted text, and the window moved by exactly the requested distance. A script
  called the same tools at the same address as Claude and Codex. This check was not run from Codex.
- Deleted the test file and the 19 screenshots these input tests left on each Mac.
- `tests/run.sh mac-update` passed on its first run in a disposable VM. It installed three updates and
  restored the old app all three times the new one quit or froze, once with the sender disconnected.

## Follow-ups

- Paste selects everything first, so it replaces the whole document or field. The tool description does
  not say so, and a client cannot ask to insert instead. This change did not touch paste.

Not a follow-up: right after typing `hello` in TextEdit, an open autocorrect suggestion cancelled that
selection, so the pasted text landed at the end. Paste needs no special handling for this.
