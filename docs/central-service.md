# Central service

## Purpose

Sign in to ChatGPT once per workspace. Let authorized Agent devices run conversations without separate logins.
Keep conversation history and context available independently of any execution device.

The service owns account access, conversation storage, and agent loops. Devices provide the UI
and execute authorized tools. The device where the user types remains separate from the loop host.

## Account access

- Keep the refresh token in protected storage on the service. Devices never refresh it.
- Serialize refreshes per account session and save each replacement before serving more requests.
- Authenticate devices with the existing device identity and encrypted connection.
- Let the existing explicit device approval cover the account access needed for execution.
  Explain that access in the pairing flow without adding another approval step.
- Keep account delegation separate from permission to control another device. Access to the account
  must not create reverse shell or desktop access.

The service makes all provider requests. It does not distribute access tokens to devices.
Revoking client access stops new requests from that client. Execution-device grants and each
conversation’s allowed targets remain separate. Report the status of actions already dispatched.

## Conversation permissions

Register execution targets once. Store a separate allowed-target list on each conversation.
The service enforces that list on every tool submission. No model tool can edit it.
Full shell access still lets a process alter files owned by that OS user. While the service runs
under the same user on an execution target, this is not isolation against a hostile agent.
The user accepted this limit for now. A shell on a trusted UI device can also use its local control
socket to make user-level service requests. A future service host outside the execution targets
protects the service files, but does not by itself isolate those client sockets.

| Starting device | Initial allowed targets |
| --- | --- |
| MacBook | MacBook and mini |
| Mini, including future background agents | Mini |

Copy the starting device’s defaults when creating a conversation. Later default changes affect
only new conversations. Opening a conversation from another device does not expand its permissions.
Users can explicitly add and remove targets through the UI.

Devices with Admin access can list and continue all conversations in that workspace. UI access alone does not
register the client’s machine as an execution target. The service host gets no implicit tool access.

## Conversation storage

- Store a stable conversation ID, ordered messages, sender device metadata, model settings,
  screenshots, tool requests and results, and execution status.
- Store large screenshots separately and reference them by stable ID. Avoid resending unchanged data.
- Keep tool request IDs and original target hosts. Reconnection must not repeat an action.
- Keep one active loop per conversation in the service. Clients never run that loop.
- Reopening the MacBook reconnects its UI to the conversation running on the service.
  This does not give another device permission to control the MacBook.
- Central storage does not authorize execution on every device. Check the conversation’s grants.

## Availability

Move the central service from the Mac mini to dedicated remote infrastructure. Target 99.99%
availability over a year, or about 53 minutes of downtime. Account access, workspaces, history
and model requests must work independently of any personal device. Losing a Mac should affect
only tools that need that Mac. [Agent.app startup](plans/mac-startup/README.md) covers
restoring access to those tools.

Model requests stop while the service is unavailable. Restore durable conversations after restart,
retrieve pending tool results using their original IDs, and report uncertain work without resubmitting
it. Closing a UI client does not stop a running conversation.

Monitor availability from outside the service. Alert on failures. Run redundant instances,
test automatic failover and restore a backup into an isolated environment. Verify that only
one instance runs each conversation during recovery.

To test independence, power off every Mac. On the iPhone, open a workspace, read its history
and continue a conversation. Check that a tool requiring an offline Mac reports that device
as unavailable and the conversation can continue.

## Completed token-sharing proof

Use the MacBook as the temporary refresh owner and the mini as a second inference client.

1. Stop competing refreshers for the selected session.
2. Run a small model request concurrently on both devices using the same access token.
3. Refresh once and persist the replacement in protected storage.
4. Test the old and replacement access tokens on both devices after refresh.
5. Restart Agent and verify its saved session still works.

Keep tokens out of arguments, files, logs, and reports. Send the mini’s access token only through
the encrypted connection and hold it in process memory. Do not copy the refresh token, revoke the
live account, or deliberately reuse an old refresh token.

A successful proof establishes observed behavior for this session. It does not establish a
permanent provider guarantee, independent device sessions, or selective revocation.

## Evidence

- [OpenAI accounts and sessions](https://developers.openai.com/siwc/token-sharing-open-source/profiles-and-sessions)
  requires coordinated refreshes and saving replacement tokens.
- [OpenAI remote-host guidance](https://developers.openai.com/siwc/token-sharing-open-source/self-hosted-vms)
  supports credential transfer but does not provide host-specific revocation for transferred sessions.
- [OpenAI token reference](https://developers.openai.com/siwc/token-sharing-open-source/token-reference)
  documents one-hour access tokens and replacement refresh tokens.
- [Shared-access proof and central service log](../logs/2026-11-09-15-37-central-service.md)
  records six successful inference requests. Both Macs used the same token concurrently before
  refresh. Both old and new access tokens worked on both Macs immediately after one refresh.
  The replacement was saved to Keychain, and Agent loaded its models after restart.

The proof established shared-token feasibility. The selected architecture instead keeps tokens
and loops in the service. No refresh token was sent to the mini during the proof.

Implementation is tracked in the [delivery log](../logs/2026-11-09-15-37-central-service.md).

## Startup

These steps describe the current Mac mini installation while remote hosting is pending.

Install the service from its own copy of the signed CLI so replacing Agent.app leaves
the running service alone.

```sh
mkdir -p ~/Applications/AgentService
cp -n ~/Applications/Agent.app/Contents/MacOS/agent ~/Applications/AgentService/agent
~/Applications/AgentService/agent service install
```

This installs `~/Library/LaunchAgents/com.iamnoah.agent.service.plist`. The service starts at login,
continues while the screen is locked, and restarts after a process failure. It does not run before
that user logs in after a reboot. It runs separately from the desktop UI and Swift helper.

The service listens on tailnet port 47322. Agent apps connect to it there, and a Mac with Tool access
keeps one connection open so the service can reach its tools. The service never connects to a device.
Each client installation can link to several workspaces on that service.

Claude Code and Codex use an MCP address at `127.0.0.1:47323` on the mini. Tailscale adds HTTPS and
keeps it inside the tailnet. This needs setting up once.

```sh
tailscale serve --bg 47323
```

Turn it off with `tailscale serve --https=443 off`.

## Files

The service keeps its files apart from the Mac app, which uses
`~/Library/Application Support/Agent/`. Each workspace is one folder with one file.

```text
~/Library/Application Support/AgentService/
├── service.sock              reached by `agent service device`
├── test_client.json          the temporary MCP test token, until client sign-in is built
└── workspaces/<workspace_id>/
    ├── workspace.json
    └── tool_calls/           each tool call, with its result and screenshot for a day

~/Library/Logs/AgentService/service.log
```

`workspace.json` holds:

- `name`
- `secret_key_hash`
- `chatgpt_host_id`, which identifies the workspace to ChatGPT at sign-in
- `device_by_id`, with each device's name and its `admin` and `tool` access
- `device_request_by_id`, the join requests an Admin can approve or deny for ten minutes
- `invite_by_id`, with the access each invite offers
- `client_by_id`

Conversations add `conversations.json`, `conversations/` and `transfers/` to the same folder.

`test_client.json` holds the hash of the test token, one `workspace_id` and one `device_id`. The
service reads it on every request, so deleting it turns the token off at once.

Keychain holds the secrets. The service's identity is `com.iamnoah.agent.service`. Every app
build trusts its certificate, so keep that entry. Each workspace's ChatGPT login is
`com.iamnoah.agent.workspace.<workspace_id>.chatgpt`.

To delete a workspace, delete its folder. The service then forgets the workspace and removes
its ChatGPT login. Deleting the whole `AgentService` folder makes the service restart empty.
Stop the service before editing `workspace.json`, since it reads the file only when it starts.

## Running service

The service runs on the mini separately from Agent's desktop process. Closing either client leaves
central tasks running. Restarting the service interrupts its loops; use Retrieve results for saved
pending requests before sending more work.


## Link a device

On a device with Admin access, open **Workspace → Devices → +**. Choose the roles to offer.
Send the invite link or let the other device scan the QR code. Changing the roles updates
both the link and the code. Previously shared links still offer their original roles.

On the other device, open the link, check the workspace and roles, and choose **Request access**.
The request appears at the top of **Devices** for ten minutes. Choose **Approve** to add the
device or **×** to deny the request.

Use the pencil in **Devices** to edit a name or change [access](workspaces/README.md#access).
The device also needs local approval for the tools it provides.

A Mac with Tool access connects to the service while Agent is open and reconnects after a drop.
Removing its Tool access closes that connection. A Mac that is asleep, or where Agent is closed,
shows as offline and runs nothing.

## Recovery

Keep the service's Keychain identity when changing builds. Back up the `AgentService` folder
while the service is stopped. Client selection and screenshot caches live under
`~/Library/Application Support/Agent/client` and are disposable.

After a restart, interrupted work is marked explicitly. Saved tool IDs remain attached to their
original target. Retrieve results does not submit another action. If a target also stopped before
saving its result, the action remains uncertain and must not be repeated blindly.

## Conversation device selection

Messages have a sender device but no preferred tool device. Chat is available from every workspace admin
regardless of the conversation's enabled devices. The model must select a device ID for each
tool call. The service checks conversation access when dispatching tools and retrieving results.
Device names stay visible in chat, with disabled devices shown in gray. Defaults for new conversations live in Conversation settings.

## Source ownership

`src/agent/service/` runs independently of the desktop UI. Its `chat/` directory owns the loop and
conversation persistence; `chatgpt/` owns credentials, refresh, and inference. The app keeps the
browser callback listener and sends the login result to the service. Shared views and service
messages live in `src/agent/protocol/`. Pairing and execution endpoints live in `src/agent/devices/`.
`service_paths.rs` names the service's folder, socket and log. `workspace_files.rs` reads and
writes the workspace folders.

## Deferred account work

Account switching and an in-app usage display remain deferred.
