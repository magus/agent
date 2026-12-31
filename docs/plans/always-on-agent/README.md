# Always-on agent

## Status

Proposed. Start with one personal agent and one real iMessage exchange.

## First test on the Mac mini and iPhone

This manual acceptance test needs the Messages integration and shared memory described below.
Noah is the only tester. It checks whether he can text the agent about something he told it in
the app. Use one direct Messages thread between Noah's iPhone and the mini's iMessage address.

1. On the mini, open Messages → Settings → iMessage. Under “You can be reached for messages at,”
   identify the address Noah can text from his iPhone. Configure Agent to handle that thread.
2. Pick a word. In the Agent app, say “Remember the word” followed by your word. Wait for Agent
   to confirm, then close the app. Leave the service running.
3. From Messages on the iPhone, text the mini's address: “What word did I ask you to remember?”
4. Pass if the iPhone receives exactly one reply in that thread with the word from step 2.
   Check Agent's activity history for the incoming question and the outgoing reply to that thread.

## Agent name and Messages address

The agent's name defaults to **Agent**. Let Noah rename it once from either client. Store the name
with the agent so both clients use it. **Joah** is one possible name for the mini setup.

Messages uses the Apple Account signed in to Messages on the mini. For this test, its reply comes
from the email address or phone number Noah texted. The label Noah sees on his iPhone depends on
his contacts and Messages name sharing. He can save that address as Joah in Contacts if he wants
the thread to show Joah. [Apple's guide to Messages settings](https://support.apple.com/guide/messages/icht39422/mac)

## Where the agent lives

The [central service](../../central-service.md) already stores history and runs the model.
Today, each [agent loop](../../../src/agent/service/chat/agent_loop.rs) belongs to a conversation.
Give the personal agent a stable identity there. Keep its memory, unfinished work, and reminders
with that identity. A paired Mac provides access to Messages. Moving the service to another host
with its saved state should preserve what the agent knows.

Keep ordinary chat and one-off tasks as entry points. A Messages thread still identifies its
participants and where to reply. All entry points reach the same agent.

## How a turn works

1. Save the incoming event in the [workspace inbox](../inbox/README.md) before acknowledging it.
   Record its source ID, sender, thread, and time. App messages, incoming iMessages, and due
   reminders can each wake the agent.
2. Run one turn at a time. If another event arrives, keep it in the inbox. Between events the
   service can sleep until a message arrives or a reminder comes due.
3. Give the model the event, its conversation context, and the agent's short notes. Let it look
   up the original messages when a detail matters. Keep the full history in storage.
4. Let the agent update its notes, schedule or replace a reminder, reply privately, or send an
   iMessage to a specific thread. Some turns end after updating the notes.
5. Record what happened. After a restart, resume pending work. Recognize duplicate events and
   outgoing message echoes. If delivery is uncertain, check the original send before trying again.

## What it remembers

Start with two plain-text notes, readable and editable by you and Agent from either client.

- **Things to remember** holds durable preferences and facts you want Agent to use again.
- **Unfinished work** holds the outcome you asked for, who or what Agent is waiting on, and a
  reference to the relevant message or reminder. Clear an item when the job is done.

Reminders are [scheduled inbox items](../inbox/README.md#schedules), so they fire even if nobody
opens a chat. Keep the source messages so you can inspect or correct a note. A one-off question can
finish in one turn without creating an entry in either note.

## Who is speaking

An instruction from you can authorize a job. A message from someone else can supply information
for that job. Each inbox item keeps [its source](../inbox/README.md#sources), including the
sender's address for a text, so Agent can recognize the address you designate. Preserve device
grants and keep private notes out of third-party replies. Show the recipient
and exact text of each send in your private activity history.

## Build order

1. Build the [workspace inbox](../inbox/README.md) and the
   [Messages tool](../messages-tool/README.md), then connect the mini to one direct
   Messages thread. Read incoming messages with their sender and
   thread, reply in the same thread, and recognize the mini's own outgoing messages.
2. Give the service one agent, its editable name, and the two notes. Connect the
   app and the Messages thread to the same loop. Run the first test above on both devices.
3. Test recovery separately. Restart the service and ask for the same word again. Deliver the
   same incoming event twice and verify that it produces only one reply.
4. Test reminders. From the iPhone, ask Agent to text you in five minutes. Close the client
   and verify that one reminder arrives in the same Messages thread when it is due.
