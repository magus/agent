# Workspace clients

An Admin pairs clients directly with a workspace and chooses which devices each client can use.
A standalone CLI can call those devices without the Agent app, a model account, or a conversation.

[Open the clickable wireframes](wireframes/index.html)

## First milestone

On Mac or iPhone, an Admin can open a workspace, choose the devices a client can use, and approve
its pairing request. The milestone is complete when the paired CLI can call an allowed device and
loses access when the Admin deletes the client. Defer model sign-in and conversation UI. Reuse
working services and preserve user data while replacing the app UI.

## Proposed screen map

Use the state picker to review each outcome independently. Copy the URL to share that preview. Clicking through a flow shows its
next screen. The requester and Admin previews use separate examples.

**11 unique screens.** Ten are shared by Mac and iPhone. The app’s Settings screen is Mac-only.
Count each app destination once, including a dedicated picker or form presented as a sheet.
Each row below names one screen. Dialogs, system share sheets, and changes within a screen
are described in its row. The names are working titles.

| #   | Destination        | Status   | Contents and exits                                                                                                                                                                                                                    |
| --- | ------------------ | -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | Welcome            | Approved | Show the Agent icon and name above Create workspace → 2 and Join workspace → 3. If startup fails, either button retries the connection. If the retry fails, show “Service unavailable” in a toast.                                    |
| 2   | Secret key         | Approved | Acknowledge the key, then create the workspace.                                                                                                                                                                                       |
| 3   | Join workspace     | Approved | Open the Join sheet, paste an invite, and review its access. Request access → 5. A saved key links directly.                                                                                                                          |
| 4   | Workspace          | Approved | Tap the workspace name to switch → 5. Admins can open Settings → 6, Devices → 7, and Clients → 9. Other members see their device name, connection status, and Tool badge when granted.                                                |
| 5   | Workspaces         | Approved | List memberships and pending requests. An approved request becomes a normal entry. Select → 4. The toolbar + opens Add workspace as an iPhone sheet or Mac dialog. Create → 2. Join → 3. Opens as a sheet when a workspace is active. |
| 6   | Workspace settings | Approved | Edit the name inline. Replace the secret key → 4. Close → 4.                                                                                                                                                                          |
| 7   | Devices            | Approved | Review incoming requests first. Below, edit device names and access in place. Invite → 3 on the recipient.                                                                                                                            |
| 8   | Settings           | Approved | Open from the Mac menu bar via Agent → Settings. Close to return to the previous view. Includes Open at login and Computer Use permissions.                                                                                           |
| 9   | Clients            | Approved | List clients and their pairing status or last seen time. New → 10. Select → 11.                                                                                                                                                       |
| 10  | New client         | TODO     | Name the client. Select any devices it can use, or leave the selection empty. Create → 11.                                                                                                                                            |
| 11  | Client details     | TODO     | Sheet over Clients. Copy the command or review pairing. Confirm deletion only for a paired CLI. Close or delete → 9.                                                                                                                  |

**New workspace creation.** Choosing **Create workspace** opens **Secret key** with a proposed secret key.
Place a copy icon beside the key. Below it, explain that anyone with the key can grant Admin access
and that it restores access after the last Admin device is lost. Enable **I saved my key** after
three seconds. Selecting it changes the button to **Create workspace**. Only this second action
sends the request. If it fails, show **Failed to create workspace** in a toast. Keep the key and
the **Create workspace** button available for another attempt.

**App URLs.** Use `agent://` as the URL scheme throughout Agent. It matches the app’s display
name and leaves room for features outside workspaces. A workspace invite uses
`agent://workspace/invite/<guid>`.

Admin and Tool are independent toggles. Keep each explanation below its toggle in every state.
Keep the invite link on one line with the copy icon at its trailing edge, as on Secret key.
Show a QR code above the link. Encode the same URL so scanning opens Join workspace with
the invite already filled in. Refresh both when the Admin changes the offered access.
An unnamed workspace gets a default name made from an adjective and a noun.
Each link identifies one invite. The service must store its workspace and
roles, derive access from that record at enrollment, and reject recipient-supplied grants.
Changing the selection produces a separate link. On receipt, show the granted roles as read-only
badges. The recipient still requests access
and an Admin approves the device. The secret-key recovery path is independent of invites.

**Workspace settings.** An Admin can edit the name with the pencil and save with the checkmark
or Return. Trim surrounding whitespace. Names must contain 1–64 Unicode scalar values and no
control characters. Different workspaces can have the same name. Use the workspace ID for changes.

The replacement dialog shows the proposed key with a copy icon. As on screen 02, “I saved my key”
stays disabled for three seconds. Pressing it changes the button to a red “Replace key” in the
same dialog. Only “Replace key” activates the new key and returns to Workspace. Cancel keeps the
current key valid. Linked devices keep their access and pending invite requests stay pending.

Removing the last Admin requires the saved secret key. If it is unavailable, the Admin can replace it
from the removal warning. Removing Admin access remains a separate decision.

**Mac app settings.** Choose **Agent → Settings…** or press Command-comma to open the
**Settings** sheet over the current screen. **Open at login** starts Agent when you log in to
this Mac. Under **Computer Use**, select **Accessibility** or **Screen Recording** to open
that permission in System Settings. Agent checks both permissions again when you return.
Close the sheet with ×, Escape, or a click outside it. Your previous screen stays in place.

The diagram uses the same numbers and names. A fresh install starts at 1, an invite at 3,
and a returning member at 4. Arrows show forward choices and switches. The table includes exits.

```mermaid
flowchart TD
    S1["1 · Welcome"] -->|Create| S2["2 · Secret key"]
    S1 -->|Join| S3["3 · Join workspace"]
    S2 -->|Create after saving key| S4["4 · Workspace"]
    S3 -->|Request submitted| S5["5 · Workspaces"]
    S4 --> S5
    S5 -->|Select workspace| S4
    S5 -->|Add| Add([Add workspace])
    Add -->|Create| S2
    Add -->|Join| S3
    Add -->|Cancel| S5
    S4 -->|Admin| S6["6 · Workspace settings"]
    S6 -->|Replace secret key| Replace([Replace key])
    Replace -->|Confirm| S4
    S4 -->|Admin| S7["7 · Devices"]
    S7 -.->|Recipient opens invite| S3
    S7 -.->|Admin decides request| S5
    S7 -->|Replace missing key before last Admin removal| Replace
    MacMenu((Mac app menu)) -->|Agent → Settings| S8["8 · Settings"]
    S4 -->|Admin| S9["9 · Clients"]
    S9 --> S10["10 · New client"]
    S10 -->|Create| S11["11 · Client details"]
    S9 -->|Select| S11
    S11 -->|Delete| S9
```

**Decisions to test in the map.** Adding a second workspace reuses the first-launch choices;
backing out must preserve the original workspace. Sending an invite and opening it happen on
different devices. On a fresh workspace with no eligible devices, the client form needs only a name.
The workspace names in the current build look like IDs; the picker needs names people can
recognize if switching is going to work.

## Screen captures

Start the [gallery](../../../tests/ui/screen_gallery/README.md) at first launch. Show Mac and
iPhone together. Capture the key, the workspace, and the invite decisions. In Devices, capture
the list, access changes, and confirmation. In Clients, capture the empty list, form, pairing
command, approval, expiry, paired details, and deletion. Reuse the same frame when paths meet.
Verify calls and rejection in the CLI tests. Keep candidate images pending requester sign-off.

Sheets dismiss with a downward swipe, the grabber, a click outside, or Escape. Dismissing New client
preserves its name and device selection when reopened in the current workspace.

Add workspace replaces the switcher over the active workspace. Cancel reopens the switcher.
Before joining a first workspace, the parent is the requester’s Workspaces screen.

The requester’s workspace row shows Pending and the time until expiry beneath the name. A trailing
× cancels the request in the same position as the active workspace’s checkmark. Approval makes
the row selectable. Denial and expiry remove the pending row. Admins see incoming requests above enrolled devices in Workspace →
Devices. Show Pending and an Approve link directly below the device name. Show the remaining
approval time beneath them, for example “Expires in 7 minutes”. Use the service’s `expires_at`
deadline on both sides. The ten-minute window starts when the request is created. Reopening a
view keeps the same deadline. The trailing × denies the request. Requests and enrolled devices show their granted badges together at the
right edge. Approval moves the device into the list. Denied or expired requests disappear
from the Admin’s list. List connected devices alphabetically by name, then offline devices by
most recent contact.

The connection icon aligns with the device name. Below it, show “This device”, “Connected”,
or “Offline” followed by the time since last contact.
Show a badge for each granted role. Leave the space empty when neither role is granted. The trailing pencil edits the device name and roles together.
The checkmark saves both after any required removal confirmation. Leaving the row discards the
draft. Workspace names still use their own inline editor.

Each state picker marks its default and current state. The default Devices preview shows four devices
together, one per Admin and Tool combination. Two devices are offline with different last-seen times. A connection icon
precedes each name. “This device” identifies the viewing Mac or iPhone. In Last Admin, that device
is the sole Admin. Removing its Admin access returns to the workspace with management hidden. Incoming request and Empty list have
their own previews.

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

Approve a workspace device with the access on its invite. An Admin can later disable
Admin or Tool independently. Pairing a client does not enroll
the caller as a device.

“Unpaired” means the entry has no active request or paired CLI. “Pairing” means a CLI is
waiting for approval. Denial or expiry returns it to Unpaired. “Last seen” starts when pairing succeeds and updates on each accepted CLI call.
Show clients that are pairing first. Open one to compare the terminal code, Client ID, and
allowed devices before approving. Use the same Client ID label after approval. List one allowed device
per row, in the same order as the creation form. Show the pairing command with its copy control inline.
The client list shows the name and last seen time for paired clients. Sort them by most recent contact.

The workspace service stores the entry GUID, name, and selected device GUIDs. Approval binds
the entry to one caller public key. Record the time of successful pairing, then update it on each accepted operation, including
calls to state. These records survive restarts. Deleting an entry ends its
pending request and approval. An Admin can immediately reuse the name for a new entry, which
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

Each entry pairs with one CLI. The first CLI to ask holds the entry until an Admin approves or
denies its request, or the request expires. If that CLI runs the command again, show the same
code. Turn away any other CLI with an error that the client is already pairing. Once the entry
is paired, the error says so. To use another CLI, create another client.

The service assigns a random four-digit code, preserving leading zeros. Bind it to the request,
entry GUID, and public key. Display the code in the CLI and on the pending request. The Admin
compares the codes before approving. Consume the code on approval. Discard the request on denial,
deletion, or expiry after ten minutes. A service restart preserves the original deadline.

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

The earlier native form and service both require a device selection. When implementing the reviewed
form, allow an empty selection in both places. Keep the Tool access check for every selected device.

1. Test in disposable workspaces. Verify the first flow on Mac and iPhone without a model account.
2. Check the empty client list, create the first entry, and verify the populated list. Pair from a machine with only the CLI. Test expiry, single use,
   a second CLI during and after pairing, and deletion during pairing.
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
