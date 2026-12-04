# Workspace clients

An Admin pairs clients directly with a workspace and chooses which devices each client can use.
A standalone CLI can call those devices without the Agent app, a model account, or a conversation.

## First milestone

On Mac or iPhone, an Admin can open a workspace, choose the devices a client can use, and approve
its pairing request. The milestone is complete when the paired CLI can call an allowed device and
loses access when the Admin deletes the client. Defer model sign-in and conversation UI. Reuse
working services and preserve user data while replacing the app UI.

## First time in Agent

Start the design review here. These are proposed screen states, not final app copy.

| Moment                        | What the person sees                                                                                                                                                                        |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Open Agent with no workspaces | Two choices: create a workspace or link this device to one. Skip a separate welcome screen.                                                                                                 |
| Create a workspace            | Show the issued secret key and explain why to save it. Once the person confirms they saved it, open their workspace.                                                                        |
| Follow an invite instead      | Open the request for that workspace directly. After submission, show that this device is waiting for an Admin and let the person cancel. Offer secret-key recovery within the linking flow. |
| Arrive as an Admin            | Show the workspace name and two rows: Devices and Clients. Keep pairing instructions inside Clients.                                                                                        |

**First review:** show a fresh launch on Mac and iPhone, then follow the create path through
saving the key to the workspace. Review the invite path separately.

## Everyday use

| I want to…                | Proposed path                                                                                                                                                                                                                  |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Return to my workspace    | Open the last workspace I used. Select its name to switch. Try a picker on iPhone and a list beside the workspace on Mac.                                                                                                      |
| Check or connect a device | Open Devices. Show names and connection status. Offer connection here. Open a device for rename and access settings.                                                                                                           |
| Pair my first client      | Open Clients. In the empty list, offer one create action. Enter a unique name and choose devices on one form. If none are eligible, offer a way to connect one and return.                                                     |
| Finish pairing            | In client details, copy the command and run it in the CLI. When the request arrives, show the caller ID, selected devices, and matching code together for approval or denial. After denial or expiry, offer the command again. |
| Check or end access       | Open Clients for pairing status and last use. Open a paired client for its full ID and device selection. Put deletion in its menu and explain its effect at confirmation.                                                      |

The return destination is a proposal to try. Review it with one workspace and with two before
settling navigation. Show each working change with its exact copy and ask for sign-off.

## Screen captures

Build the [screen gallery](../../../tests/ui/screen_gallery/README.md) alongside the app.
Start with one flow on Mac and iPhone:

| Flow               | Captures in order                   |
| ------------------ | ----------------------------------- |
| Create a workspace | First launch → Save key → Workspace |

Use a sample key. Show both platforms under each title. These are proposed gallery titles.
Leave the description empty when the title and image explain the state.

As each flow works, walk it from its normal entry point. Capture every distinct screen in order.
Reuse a capture when two paths reach the same state. Include a variation when it changes what
someone sees or can do, such as waiting for approval, retrying an expired request, or confirming
deletion. Verify CLI results in the flow test. Capture the app when its state changes.

For each batch, compare the existing gallery entries with the rebuilt flow. Keep the ones that
still fit, rename unclear titles, and retire entries when their screens leave the app. Generate
the captures, open the gallery, and check the sequence and wording against the running app.
Show the batch for sign-off before accepting the reviewed images as references.

## Visual references

The [local screenshots and recordings](../../../.scratch/2026-12-04-03-27-workspace-client-references/)
show these ideas for the first milestone:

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
