# Workspace inbox

## Status

Next feature to build. The design is agreed except for the screens. Nothing is built yet.

## What it is for

Each workspace has an inbox. Anything that needs Agent's attention becomes an item in it.

| Who adds items | How                                                                             |
| -------------- | ------------------------------------------------------------------------------- |
| You            | Write one in the app                                                            |
| Any program    | Send text to an [inbox URL](#inbox-urls)                                        |
| Agent          | Add work for itself to pick up later                                            |
| People texting | A script on the mini [forwards each text](#imessage-forwarding) to an inbox URL |

The inbox will be the main way the [always-on agent](../always-on-agent/README.md) receives anything. It
sees what is new, reads items, acts, replies, and adds items for itself. That is how it wakes itself up,
keeps going and manages ongoing work. The two are designed to fit together, and the inbox is built first.

- You add “Find a plumber for Tuesday”. Later you open the item to see what Agent did.
- A build script reports a failure. It shows up as an item from “Build server”.
- Agent texts Sam, then adds “Check whether Sam replied” for tomorrow at 9.

Inbox URLs make it easy to connect new things. A quick script, a web app or another app needs only a URL, and
Agent itself does not change. [iMessage forwarding](#imessage-forwarding) works this way.

## An item

An item holds its text, its source, when it arrived, its status, and the replies under it. You and Agent
can both reply, so you can see how Agent handled something and follow up in the same place.

| Status  | What it does                                                  |
| ------- | ------------------------------------------------------------- |
| New     | Wakes Agent                                                   |
| Active  | Agent is working on it, and picks it up again after a restart |
| Waiting | Quiet until you reply or its time comes, then it is new again |
| Done    | Hidden until you follow up, then it is new again              |

There is no “read” status. An item that was read but not acted on could get lost.

## Schedules

However an item is added, it can come now, once at a later time, or on a repeat: daily, weekdays, weekly
or monthly.

- A scheduled item becomes new when its time comes. This covers reminders, so they need no list of their own.
- Each repeat adds a fresh item with its own status and replies. If the last one is not done, the next is
  skipped, so they do not pile up.
- Times follow your time zone. A 9:00 repeat stays at 9:00 when the clocks change.
- If the service was down when an item was due, the item becomes new once, when the service is back.

## Inbox URLs

Create one in the app and name it, as with a client or device. Copy the URL into whatever will use it.
Everything sent there appears in the inbox as coming from that name.

```sh
curl -d 'The build finished' https://<service>/inbox/<random-id>
```

The random ID is all the URL needs. The service looks it up to find the workspace and the name.

- **Any text works, including JSON.** The body becomes the item's text, with no required fields. Add
  `?at=` or `?repeat=` to the URL to schedule it.
- **It only adds items.** Someone with the URL cannot read the inbox or see replies.
- **See and delete every URL in the app.** The full URL can be copied again at any time. If one leaks,
  delete it and create another.
- **POST only.** Link previews and browsers open URLs on their own, which would add items by accident.
- **Saved, then accepted.** The service answers `202` once the item is on disk. A sender that retries can
  include an `Idempotency-Key` header, and the same key adds one item.

The service is reachable only inside the tailnet for now, which covers Noah's own devices and scripts.
Outside services such as GitHub need the [public server](../workspace-clients/README.md#build-order).

## Sources

Every item shows where it came from. The service sets the source, and nothing in the text can change it. A
message sent to the “Build server” URL that claims to be from Noah still says “Build server”.

| Added by     | Source                                |
| ------------ | ------------------------------------- |
| You          | You, and the device you used          |
| An inbox URL | The URL's name                        |
| Agent        | Agent, and the item it was working on |

Agent uses the source to judge how much weight an item carries. Items you add in the app are instructions
from you. Items from a URL are not, unless the context says otherwise: a text from the number Noah
designates is from Noah, and a text from anyone else is not. This is the model's judgment. Nothing in the
service enforces it.

## iMessage forwarding

A script on the mini watches Messages with [imsg](https://github.com/openclaw/imsg) and posts each new text to
an inbox URL named “iMessage”. It includes the sender, the thread, and whether the text came over iMessage or
SMS, whose sender numbers can be faked. It uses the message's own ID as the `Idempotency-Key`, so each text
arrives once.

We write it on the mini and give it a URL. It is not part of Agent.app or the service. It only brings texts in.
Agent texts back with the [Messages tool](../messages-tool/README.md).

## The inbox tool

Agent works with the inbox through one tool, **inbox**:

```text
{ operation: "list", status }              items, with their source and status
{ operation: "read", item }                one item and its replies
{ operation: "reply", item, text }         add a reply that you can see in the app
{ operation: "add", text, at, repeat }     add an item for itself, now or on a schedule
{ operation: "update", item, status, at }  change the status, or when to look again
```

When an item becomes new, the service wakes the always-on agent, which uses this tool to look. How that
agent runs belongs in [its own plan](../always-on-agent/README.md).

Clients such as Claude Code and Codex do not get this tool for now.

## Screens

Design these with Noah before building them.

- **Inbox.** The items, and one place to add them: write the text, then choose now, later or repeating.
  **New URL** sits beside it.
- **Item.** The text, the replies, the status, and a place to follow up.
- **Inbox settings.** Every URL, scheduled item and repeat, each with delete.

## Build order

| Step                      | Done when                                                                                   |
| ------------------------- | ------------------------------------------------------------------------------------------- |
| 1. Data model and service | `curl` adds an item once. A scheduled item becomes new on time. Both survive a restart.     |
| 2. Inbox tool             | A model can list, read, reply to, add and finish items.                                     |
| 3. Inbox in the app       | You add an item on iPhone, see it on the Mac, follow up on it, and create and delete a URL. |
| 4. iMessage forwarding    | A text to the mini appears as an item once, with its sender.                                |

Until step 3, a command on the mini creates URLs. Step 4 needs only a URL, so it can be tried any time after
step 1. It is also [step 4 of the Messages tool](../messages-tool/README.md#build-order).
