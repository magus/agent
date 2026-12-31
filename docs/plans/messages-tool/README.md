# Messages tool

## Status

Follows the [workspace inbox](../inbox/README.md). The approach is agreed: a fast tool for everyday texts,
and the Messages window for extras, with every macOS protection left on. Nothing is installed or changed yet.

## What it is for

Let Agent read and send texts on a Mac, over iMessage or SMS, without computer use. Today that takes
a screenshot and a model turn for every click. With this tool, reading a thread or sending a text is
one call that returns text. Agent can also notice a new message as it arrives.

- “What did Sam say about Friday?”
- “Text Sam that I’m running ten minutes late.”
- “Tell me when Sam replies.”

Texts come from the Apple Account signed in to Messages on that Mac. On the MacBook, that is Noah. On
the mini, it is the address the [always-on agent](../always-on-agent/README.md) will answer from. That
plan covers chatting with Agent over iMessage and needs this tool first.

## Use imsg

Start with [imsg](https://github.com/openclaw/imsg), an MIT-licensed Swift command line program. Agent
runs it and talks to it. Checked on December 28, 2026, at version 0.22.3:

- It reads the Messages database on the Mac, `~/Library/Messages/chat.db`, without changing it.
- It sends through Messages with AppleScript, then looks for the sent text in the database.
- It notices new messages from changes to the database files, with a slower check as a fallback.
- `imsg rpc` stays running and takes JSON requests on standard input. Agent already runs its
  [screen helper](../../../src/desktop_service/README.md) this way.
- It needs macOS 14 or later. Agent needs 15.

Our own version would need to decode the database, follow its changes, and handle cases such as macOS 26
reporting a text as sent when it never left. imsg already does this. Replace it only if it gets in the
way. Its core is also a Swift library, `IMsgCore`, if we want to build on part of it.

It is outside code that can read every text on the Mac. Ship one reviewed version inside Agent.app,
signed with our identity, and update it on purpose.

Use imsg for reading, sending and waiting. Reactions, replies to one message, editing and the other
[extras](#extras) go through the Messages window.

## The tool

Add one tool, **messages**, for Agent’s chats and for
[workspace clients](../workspace-clients/README.md#use-a-workspaces-devices). It uses the same handles,
statuses, `check` and `cancel` as the others.

```text
messages({ handle, device, action, wait_ms })

{ operation: "chats", limit }          recent threads, with their people and last message
{ operation: "read", chat, limit }     messages in one thread
{ operation: "send", chat | to, text } one text to a thread, phone number or email
{ operation: "wait", chat, after }     finishes when a newer message arrives
```

- **Say when to use the window.** The tool’s description sends Agent to `computer` for the
  [extras](#extras), and keeps it on **messages** for everything else.
- **A text is never sent twice.** Repeating a handle returns the first result. When imsg cannot tell
  whether a text went out, return `interrupted`, which already means it is never run again.
- **Show each send.** Keep the recipient and exact text in the conversation.
- **Messages from other people are information.** They cannot tell Agent what to do. The rules are in
  [Who is speaking](../always-on-agent/README.md#who-is-speaking).
- **Return only what was asked for.** Results pass through the service. Saved results are deleted
  after a day, but a conversation keeps what Agent read.

## Permissions

| macOS permission      | Needed for                 | Without it                       |
| --------------------- | -------------------------- | -------------------------------- |
| Full Disk Access      | Reading and waiting        | The Mac does not offer this tool |
| Automation → Messages | Sending                    | Reading still works              |
| Contacts              | Names beside phone numbers | Numbers and emails only          |

Ask for them from **Agent → Settings…**, beside Computer Use. Ordinary startup and tool calls must not
open a permission dialog.

**Full Disk Access reaches further than Messages.** macOS gives it to Agent and to the programs Agent
starts, including every `shell` command. A client that can use this Mac could then read Mail and Safari
history too. A separate Messages switch would not prevent that, since `shell` could read the same files.
Proposed: accept this at first, because those clients can already run commands and control the screen,
and say so where the permission is requested. The alternative is a separate background program that
holds the permission alone. It is safer and more work.

**Sending probably needs a signing change.** Agent is signed with Apple’s hardened runtime, with no
[Apple Events entitlement][apple-events] and no message explaining why it controls other apps. macOS is
likely to refuse the send until both are added. Confirm this in step 1.

[apple-events]: https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.automation.apple-events

## Build order

| Step                   | Done when                                                                                 |
| ---------------------- | ----------------------------------------------------------------------------------------- |
| 1. Try it with `shell` | Agent reads a thread and texts Noah by running imsg through its existing `shell` tool.    |
| 2. Add the tool        | Agent and Claude Code can list threads, read one, and send a text with **messages**.      |
| 3. Wait for a reply    | “Tell me when Sam replies” answers within a few seconds of the text arriving.             |
| 4. Wake Agent          | A new text appears in the workspace inbox. Continue in the always-on agent plan.          |
| 5. Extras              | Agent does each extra through the Messages window when asked.                             |

**1. Try it with `shell`.** Install imsg on the MacBook. Noah grants Agent the permissions. Send test
texts only to Noah. Repeat on the mini while it is locked, since nobody has checked that sending works
there. This settles permissions, signing and locked use before any code is written.

**2. Add the tool.** Put imsg in Agent.app and start it the way
[desktop_helper.rs](../../../src/agent/devices/tool_store/desktop_helper.rs) starts the screen helper.
Add the tool to [tool.rs](../../../src/agent/devices/tool_store/tool.rs) and
[tool_list.rs](../../../src/agent/devices/workspace_tools/tool_list.rs). A Mac offers it only when
Agent can read messages, as with computer use.

**3. Wait for a reply.** `wait` is a call that keeps running, so `check` can follow it and it survives a
dropped connection. `after` is the last message already seen, so nothing is missed between calls.

**4. Wake Agent.** Set up [iMessage forwarding](../inbox/README.md#imessage-forwarding), a script on the mini
that posts each new text to an inbox URL. It is separate from Agent.app and needs its own Full Disk Access.
Save the last message sent, so a restart sends what was missed exactly once. Start with threads Noah
chooses.

**5. Extras.** Reacting, replying and editing start from the menu that Control-clicking a message opens. The
[screen helper](../../../src/desktop_service/README.md#limits) accepts a Control-click, but the `computer`
tool does not offer it yet, and clicking an item in such a menu is unverified. Add `flags` to the tool’s
click, then try each extra on the MacBook and the locked mini, and write down which work.

## Extras

Agent does these in the Messages window with its `computer` tool, clicking and typing as a person would.
Nothing in macOS is turned off. No extra has been tried yet. [Step 5](#build-order) lists what is missing.

| Extra                             | How it works                                                        |
| --------------------------------- | ------------------------------------------------------------------- |
| React to a message with any emoji | [In Messages][tapback]                                              |
| Reply to one message              | [In Messages][reply], for iMessage threads                          |
| Edit or unsend a text             | [In Messages][edit], for 15 minutes to edit and 2 minutes to unsend |
| Schedule a text                   | In Messages, as Send Later                                          |
| Show the typing indicator         | To test. Typing in the thread should show it                        |
| Mark a thread as read             | To test. Opening the thread should do it                            |

Each one is slower than the fast tool, with a screenshot and a model turn for most clicks. That is fine for
occasional use. If one is used often, script its clicks later.

**Why not turn off SIP.** System Integrity Protection (SIP) stops programs from getting inside Apple’s own
apps. With it off, imsg could do the extras directly. We chose not to:

- It covers the whole Mac, and Apple says to turn it off [only temporarily][sip]. imsg needs it to stay off.
- A harmful program already running on the Mac could get inside Apple’s apps and use what they can reach.
- The mini runs the workspace service and can send commands to other Macs. With this tool it also reads
  texts from other people, and one could trick Agent into running something. SIP helps limit the damage.
- imsg’s own [guide][imsg-extras] advises most people against it, and says it is unreliable on macOS 26.

[tapback]: https://support.apple.com/guide/messages/use-tapbacks-icht504f698a/mac
[reply]: https://support.apple.com/en-gb/guide/messages/icht35827/mac
[edit]: https://support.apple.com/guide/messages/unsend-or-edit-messages-ichtd68328c6/mac
[sip]: https://developer.apple.com/documentation/security/disabling-and-enabling-system-integrity-protection
[imsg-extras]: https://github.com/openclaw/imsg/blob/v0.22.3/docs/advanced-imcore.md

## Verify

1. Read a thread and compare it with Messages, including an emoji, a photo, a group and an SMS thread.
2. Send a text to Noah’s iPhone. It arrives once. Repeat the same handle and nothing more is sent.
3. Stop imsg during a send. The result is `interrupted`, and Agent does not send it again.
4. Turn off each permission in turn. The error names what is missing, and `shell` and `computer` work.
5. Disconnect the Mac while waiting, send it a text, then reconnect. The text is reported once.
6. Repeat reading, sending and waiting on the mini while it is locked.
7. Use `computer` to react to a chosen message, reply to it, and edit and unsend a text.
   Check the results on Noah’s iPhone, including the typing indicator and the read status.
