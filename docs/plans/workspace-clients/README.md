# Workspace clients

An Admin pairs clients directly with a workspace and chooses which devices each client can use.
A standalone CLI can call those devices without the Agent app, a model account, or a conversation.

[Open the full screen gallery][gallery] · [Try the review build](try-it.md)

[gallery]: ../../../.scratch/2026-12-04-03-55-workspace-clients/review/final-gallery/index.html

## First milestone

On Mac or iPhone, an Admin can open a workspace, choose the devices a client can use, and approve
its pairing request. The milestone is complete when the paired CLI can call an allowed device and
loses access when the Admin deletes the client. Defer model sign-in and conversation UI. Reuse
working services and preserve user data while replacing the app UI.

## Proposed screen map

**12 unique screens.** Eleven are shared by Mac and iPhone. Desktop permissions is Mac-only.
Count each app destination once, including a dedicated picker or form presented as a sheet.
Each row below names one screen. Dialogs, system share sheets, and changes within a screen
are described in its row. The names are working titles.

| #   | Screen              | Purpose and contents                                                                                                                        | Where it leads                                                                                            |
| --- | ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------- |
| 1   | First launch        | Get this device into a workspace. Show Create and Join.                                                                                     | Create → 2. Join → 3. Retry here if startup fails.                                                        |
| 2   | Save key            | Show the workspace secret, why to keep it private, and a way to confirm it was saved.                                                       | Confirm → 4.                                                                                              |
| 3   | Join workspace      | Accept an invite or saved key. Identify the workspace and requested roles. Show pending, denied, expired, and already-linked outcomes here. | Admin granted → 4. A Tool-only Mac sees its connection confirmed here. Cancel returns to the entry point. |
| 4   | Workspace           | Identify the current workspace. Give Devices and Clients the main entries.                                                                  | Switch → 5. Settings → 6. Devices → 7. Clients → 10.                                                      |
| 5   | Workspace picker    | List recognizable workspace names and mark the current one.                                                                                 | Select → 4. Add → 1. Cancel → 4.                                                                          |
| 6   | Workspace settings  | Identify the workspace and let its Admin replace the secret key. Explain the effect before confirming.                                      | Replace → 2. Close → 4.                                                                                   |
| 7   | Devices             | See device names and connection status. Share an invite or decide an incoming access request in place.                                      | Select → 8. Opening the invite on the other device → 3.                                                   |
| 8   | Device details      | Inspect roles, rename the device, or confirm removal of access. Explain the consequence for the last Admin.                                 | Done → 7. A blocked desktop action on Mac can open 9.                                                     |
| 9   | Desktop permissions | On Mac, identify the permission a desktop action needs.                                                                                     | Open System Settings, return, and retry.                                                                  |
| 10  | Clients             | See client names, pairing status, and last use. An empty list offers creation.                                                              | Create → 11. Select → 12.                                                                                 |
| 11  | New client          | Enter a name and select allowed devices. With no eligible device, offer an invite.                                                          | Create → 12. Cancel → 10. Resume the form after connecting a device.                                      |
| 12  | Client details      | Copy the pairing command. When a caller appears, check its ID, code, devices, and access. After approval, show the paired client.           | Denial or expiry restores the command here. Confirm deletion → 10.                                        |

The diagram uses the same numbers and names. A fresh install starts at 1, an invite at 3,
and a returning Admin at 4. Arrows show forward choices and switches. The table includes exits.

```mermaid
flowchart TD
    S1["1 · First launch"] -->|Create| S2["2 · Save key"]
    S1 -->|Join| S3["3 · Join workspace"]
    S2 -->|Saved| S4["4 · Workspace"]
    S3 -->|Admin granted| S4
    S4 --> S5["5 · Workspace picker"]
    S5 -->|Select| S4
    S5 -->|Add| S1
    S4 --> S6["6 · Workspace settings"]
    S6 -->|Replace key| S2
    S4 --> S7["7 · Devices"]
    S7 --> S8["8 · Device details"]
    S7 -.->|Invite opened on other device| S3
    S8 -->|Mac| S9["9 · Desktop permissions"]
    S4 --> S10["10 · Clients"]
    S10 --> S11["11 · New client"]
    S11 -.->|Invite opened on other device| S3
    S11 -->|Create| S12["12 · Client details"]
    S10 -->|Select| S12
    S12 -->|Delete| S10
```

**Decisions to test in the map.** Adding a second workspace reuses the first-launch choices;
backing out must preserve the original workspace. Sending an invite and opening it happen on
different devices. Creating a client on a fresh iPhone workspace can lead to an empty device
list because iPhone has Admin access only. Check that someone can add a Mac and resume the form.
The workspace names in the current build look like IDs; the picker needs names people can
recognize if switching is going to work.

## Screen captures

Start the [gallery](../../../tests/ui/screen_gallery/README.md) at first launch. Show Mac and
iPhone together. Capture the key, the workspace, and the invite decisions. In Devices, capture
the list, access changes, and confirmation. In Clients, capture the empty list, form, pairing
command, approval, expiry, paired details, and deletion. Reuse the same frame when paths meet.
Verify calls and rejection in the CLI tests. Keep candidate images pending requester sign-off.

## Visual references

The [local screenshots and recordings](../../../.scratch/2026-12-04-03-27-workspace-client-references/)
are layout references. Once we agree on a screen’s purpose, contents, and exits, compare it
with a reference that solves the same problem:

- **Devices.** ChatGPT shows the device name and connection status in one row, with secondary
  actions in a menu on that row.
- **Workspaces.** Linear on iPhone shows the current workspace inline. Its picker opens on demand
  and marks the current selection with a check.
- **Clients.** Linear’s Mac sessions list gives each entry a prominent name and a quieter line
  for last activity. Try that hierarchy for paired clients.
- **Pairing.** The Moshi Hooks screen puts Copy beside the command. Try that placement for the
  client pairing command.
- **Client form.** In the second Codex recording, controls stay above the keyboard while editing.
  Check that the client name and the next action stay within reach on iPhone.

## Client records

Approve a workspace device with the access its platform supports. An Admin can later disable
Admin or Tool independently. iPhone supports Admin only. Pairing a client does not enroll
the caller as a device.

The client list shows the name, shortened ID, and last use for paired clients. Sort used clients
by most recent use. Distinguish an unused client from an entry still awaiting pairing.

The workspace service stores the entry GUID, name, and selected device GUIDs. Approval binds
the entry to one caller public key. The service records the last accepted operation time per
entry, including calls to state. These records survive restarts. Deleting an entry ends its
pending requests and approval. An Admin can immediately reuse the name for a new entry, which
gets its own GUID and requires pairing.

## Pair the CLI

The CLI knows the single service address. Run the command copied from the workspace:

```sh
agent client --id 2b925c4c-0637-4778-adb1-271fbac77123 pair
```

The entry GUID identifies the access the Admin created. The CLI generates a key pair on first
use and keeps the private key in its local profile's credential store. Its public **Client ID**
is the SHA-256 fingerprint of the public key. Reuse that key across pairings. Display the first
eight hexadecimal characters and extend the prefix when distinct keys in the workspace collide.
The CLI and workspace can both show the full fingerprint.

The service assigns a random four-digit code, preserving leading zeros. Bind it to the request,
entry GUID, and public key. Keep it unique among active requests for that entry. Display the
code in the CLI and on the pending request. The Admin compares the codes and approves one key.
Consume the code on approval. Discard the request on denial, deletion, or expiry after ten
minutes. A service restart preserves the original deadline.

The CLI learns the name from the workspace on approval. Use client-certificate TLS and check
the full key and entry GUID on each call, including on open connections. Keep the private key
outside model-readable files, arguments, responses, and logs. The workspace enrollment secret
stays out of client setup.

## Call workspace operations

```sh
agent client list
agent client --name build state
agent client --name build --device "Mac mini" shell -- hostname
```

The CLI lists its paired entries. A profile can use several workspace clients. If a name matches
entries in multiple workspaces, require the entry GUID before dispatch. Scripts can use the GUID
to keep targeting a specific entry even if its name is later reused.

**State** returns the workspace name and the devices available through the selected entry.
For each device, return its GUID, current workspace name, availability, and supported operations.
Include selected offline devices. Client ID and last used time belong to the workspace's
administrative client list. They are outside the state response.

Only a workspace Admin can rename a device in workspace device settings. Enforce workspace-wide
name uniqueness on enrollment and rename, including concurrent updates. Every client referring
to that device by GUID sees the new name on its next state call.

Share the implementations of state, shell, computer use, and file copy with built-in
conversations. Conversation settings determine their allowed devices. On every operation, check
the caller's selection, current device membership, Tool access, and local device permissions.
Check both endpoints for file copy. An Admin adding a new device to a workspace does not expand
existing selections. Defer changes to conversation controls.

## Build and verify

1. Test in disposable workspaces. Verify the first flow on Mac and iPhone without a model account.
2. Check the empty client list, create the first entry, and verify the populated list. Pair from a machine with only the CLI. Test expiry, single use,
   competing approvals, and deletion during pairing.
3. With no model running, read state, run shell, capture a desktop, and copy a file. Check state
   with an offline device and an excluded device. Try the excluded device as each copy endpoint.
   Check the separate device selection for built-in conversations.
4. Pair one profile to two entries. Check independent names, device selections, and approvals.
   Run state on one and verify that only its row's last used time changes. Check its response
   contains the workspace and device fields. Exercise a fingerprint prefix collision and
   ambiguous names across workspaces.
5. Restart the service and CLI. Revoke one entry and retry on its open connection. The other
   entry still works. Recreate the deleted name and verify that the old GUID fails. Rename a
   shared device in workspace settings and verify that all authorized callers see the change.
6. Check command output, failure messages, and logs for credential exposure. Add a skill and MCP
   endpoint after the direct interface works. An MCP client can authenticate its request outside
   the model's tool arguments, as in [Linear's MCP integration](https://linear.app/docs/mcp).
