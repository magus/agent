# Workspace clients

An Admin pairs clients directly with a workspace and chooses which devices each client can use.
A standalone CLI can call those devices without the Agent app, a model account, or a conversation.

## Workspace navigation

On Mac and iPhone, start with the workspace list. Selecting a workspace opens its sheet.
Use the sheet to connect devices, manage clients, and sign in to a model provider. Enable
**Conservations** when a provider is signed in for that workspace. It opens the conversation
list, where the user can create a conversation.

Approve a workspace device with all access its platform supports. An Admin can later disable
Admin or Tool independently in device settings. iPhone currently supports Admin only.
Pairing an external client gives it access to its selected devices. The caller's machine does
not become a workspace device.

## Workspace → Clients

Show the client list with a **+** icon to create a client. Only when the list is empty, center
the instruction **Click + to create a new client** on the screen.

1. Select **+**, enter a name unique within this workspace, and choose the allowed devices.
2. Save the entry. It appears as **Awaiting pairing** and has a copyable CLI command.
3. Open the entry to review a pending request and approve the matching four-digit code.
4. After approval, the row shows **Name**, **Client ID**, and **Last used**. Sort used clients
   by most recent use. Show **Never used** until the service accepts the first operation.
   Pairing and background connection checks do not count.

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
existing selections. Keep reply buttons in the conversation UI.

## Build and verify

1. Start with disposable workspaces. Skip migration of prototype data and use an explicit reset
   when replacing it. Check workspace navigation with the model provider signed in and signed out.
2. Check the empty client list, create the first entry with **+**, and verify that the centered
   instruction disappears. Pair from a machine with only the CLI. Test expiry, single use,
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
