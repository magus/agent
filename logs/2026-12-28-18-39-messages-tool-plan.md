# Plan a Messages tool

## Context

Noah wants Agent to read, send and watch for texts on a Mac without computer use, by using
[imsg](https://github.com/openclaw/imsg) or building something similar. The always-on agent plan uses
iMessage to chat with Agent, but no plan covered a tool for texts. He asked for one, linked as the first
feature in `TODO.md`.

## Decisions

- Propose running imsg inside Agent.app instead of writing our own. It is MIT-licensed, handles known
  Messages problems, and can run as a child process like the screen helper.
- Noah chose the approach: imsg for reading, sending and waiting, and the Messages window for extras such as
  reactions, replies and editing, using the existing `computer` tool. Extras are slower and cost more, but
  only when used.
- Leave System Integrity Protection (SIP) on. An earlier draft documented turning it off as an option. That
  was replaced because it covers the whole Mac, must stay off, and is unreliable on macOS 26. The mini also
  runs the workspace service and can send commands to other Macs. The plan keeps the reasons, not the steps.
- Hosted iMessage services were ruled out. They use a new number, start at about $100 a month, and pass
  texts through another company. Apps that imitate Messages risk being blocked by Apple.
- Try imsg through the existing `shell` tool first, to settle permissions, signing and locked use before
  writing code.
- Keep chatting with Agent over iMessage in the always-on agent plan, which now links to this tool as its
  first step.

## Changes

- Added the [Messages tool plan](../docs/plans/messages-tool/README.md).
- Linked it first under features in `TODO.md`, and from the always-on agent plan.

## Verification

- Read imsg's license, package manifest, and permission and sending docs at version 0.22.3. Its behavior
  comes from those docs. It was not installed or run.
- Read imsg's docs and launcher code, and Apple's pages on SIP and Messages. No extra was tried, with SIP on
  or off.
- The mini runs macOS 27.2.1, from the [upgrade log](2026-11-26-18-08-mac-mini-update.md) and the
  [startup plan](../docs/plans/mac-startup/README.md). An earlier draft used 15.7.5, the version before that
  upgrade. Noah caught it.
- Agent's Mac signing step uses the hardened runtime and passes no entitlements. That macOS will refuse to
  send because of this is expected, not tested.

## Follow-ups

- Noah decides whether Agent may hold Full Disk Access, which its `shell` commands would share.
- Before trying the extras, let the `computer` tool send a Control-click, which the screen helper already
  accepts. Clicking an item in the menu it opens is unverified.
- Step 1 needs imsg installed and the macOS permissions granted by Noah.
