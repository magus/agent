# Plan client sign-in and a public service

## Context

The plan had a CLI pair with a key it generated, but never said where people would get the CLI. The
service also reaches each Mac at its Tailscale address, so a first-time user would need Tailscale as
well as Agent. Noah asked for the simplest setup that connects a Mac and an iPhone and gives a client
to Claude or Codex, then approved this plan.

## Decisions

- Claude Code and Codex connect over MCP. Our own CLI moves to later.
- Everything connects to the service, and the service never connects to a device. Macs with Tool
  access hold a WebSocket open. The first version works without Tailscale.
- Clients sign in through the browser and an Admin approves a four-digit code. This replaced a
  pasted token, which Noah disliked because the secret would be copied in plain text and could be
  shared. One app holds each client, as already agreed.
- Devices keep the keys they already have. Only outside apps need tokens.
- The app’s reported name replaces Client ID, which was the fingerprint of the CLI’s key.
- HTTPS for Claude Code and Codex. Claude Code cannot use browser sign-in over WebSocket, and Codex
  does not list WebSocket.
- Client details offers Codex, selected first, and Claude. It shows only that app’s commands, each on
  its own line. Noah asked for this in place of two commands joined with `&&`, so each step is
  clear. One copy still runs them all in order.
- Starting sign-in again from the same browser replaces the waiting request. Noah agreed.
- Serve step 1 from the mini with Tailscale HTTPS. Noah is fine with its name being in the public
  certificate log. HTTPS is already on for both Macs, and the mini serves nothing yet.

## Changes

- [Plan](../docs/plans/workspace-clients/README.md): build order with status, how everything
  connects, client sign-in, and checks for each step. Deleting a workspace from the app is now
  tracked there.
- Wireframes: Client details shows the app choice and its commands, a browser code and the app’s name.
- Fixed typing a name in the New client wireframe, which threw an error and left Create disabled.

## Verification

- Created, signed in and approved a client in the Mac wireframe. Checked each Client details state
  on Mac, the unpaired state and client list on iPhone, and that Copy takes both of the chosen app’s commands.
- An idle test on the MacBook held 10,000 encrypted connections in about 100 MB of memory.
- The sign-in commands were not run. `codex mcp login` exists in the installed 0.144.1.
  `claude mcp login` comes from its documentation.

## Follow-ups

- Step 1: prove the connection on the Mac mini.
- Noah asked what happens to a copied login. The plan returns the client to Unpaired when an old
  refresh token is reused. Confirm this before building step 3.
