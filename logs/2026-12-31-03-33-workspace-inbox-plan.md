# Plan a workspace inbox

## Context

Noah plans a perpetual agent whose main input is an inbox. Items come from the user in the app, from any
program through a URL, from texts through imsg, and from the agent itself, which queues its own future work.
He asked for a page, linked as the first feature in `TODO.md`. The idea followed a post about waking a
ChatGPT dot through MCP Events.

## Decisions

- The inbox is the feature. It is built first, and the perpetual agent is built to pair with it. An earlier
  draft delivered entries into an existing conversation and began by queueing chat messages. Noah rejected
  that framing, and it was removed.
- Build order, set by Noah: data model and service, then the tool, then the app, then iMessage forwarding.
  An earlier draft put the app first.
- Four statuses: new, active, waiting and done. Each changes what Agent does. Noah's first list also had
  “read” and “blocked”. Waiting covers blocked. Read was dropped because an item could be read and forgotten.
- Items can be scheduled once or on a repeat, however they are added. Noah asked for repeats.
- Inbox URLs have a name, like a client or device. One random ID identifies the workspace and the name.
- A POST body of any text becomes the item, including JSON. The text is never taken from query parameters,
  because link previews can open such a URL by accident and logs record it.
- iMessage forwarding is a script written on the mini and given an ordinary inbox URL. It is not part of Agent.
  Noah wants the inbox to be a flexible way to hook in scripts, web apps and other apps. An earlier draft had
  Agent.app add texts over its own connection.
- The model judges an item by its source. A per-URL “can give instructions” switch was proposed and dropped.
  Noah pointed out that it would not enforce anything once items share an inbox. The service sets the source,
  so an item's text cannot change it.
- Build our own rather than use Linear or Notion. Noah raised the option and prefers fewer dependencies.
  They would replace only the list and comment screens, and texts would sit on another company's servers.
- Clients such as Claude Code and Codex are out of scope for now.

## Changes

- Added the [inbox plan](../docs/plans/inbox/README.md).
- Listed it first under features in `TODO.md` and moved “Next up” to it from the Messages tool.
- Linked it from the Messages tool and always-on agent plans. Texts now arrive through iMessage forwarding, and
  reminders are scheduled items.

## Verification

- Links and section anchors in the changed pages resolve. Nothing was built or run.
- The [MCP client matrix](https://modelcontextprotocol.io/extensions/client-matrix) lists Claude Code for
  MCP Events with poll and push, and does not list Codex.

## Follow-ups

- Design the inbox, item and inbox settings screens with Noah before building step 3.
