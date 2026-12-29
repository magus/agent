# Workspace clients

An Admin creates a client for a workspace and chooses which devices it can use. An app that supports
MCP, such as Claude Code or Codex, signs in as that client and works with those devices. It needs no
Agent app, model account in Agent, or conversation.

[Open the clickable wireframes](wireframes/index.html)

## First milestone

On Mac or iPhone, an Admin can open a workspace, create a client, choose its devices, and approve
its sign-in. The milestone is complete when Claude Code and Codex can each use an allowed device
from a fresh setup without Tailscale, and lose access when the Admin deletes the client. Defer model
sign-in and conversation UI. Reuse working services and preserve user data while replacing the app UI.

## Build order

Screens 01–09 are built. These steps come next, in order.

| Step                              | Status | Done when                                                                                                                 |
| --------------------------------- | ------ | ------------------------------------------------------------------------------------------------------------------------- |
| 1. Prove the connection           | DONE   | Claude Code runs a command on the MacBook through the mini, and the service never connects to the MacBook.                |
| 1b. Secure screen control         | DONE   | Screen control still works through the mini, and no other program on the Mac can send it requests.                        |
| 1c. Delete old results            | TODO   | A day after a call, its screenshot and output are gone from both places. Repeating the call runs nothing.                 |
| 2. Move to a public server        | TODO   | Everything works with Tailscale off on every device.                                                                      |
| 3. Add sign-in, screens 10 and 11 | TODO   | A fresh Mac, iPhone and Claude setup works from start to finish, and a second Claude is turned away from the same client. |

**1. Prove the connection.** Keep the service on the Mac mini. Each Mac with Tool access opens a
WebSocket to it. Give Claude Code and Codex an MCP address and a temporary test token limited to one
Mac. Serve that address from the mini with Tailscale HTTPS, which is already on. Remove the test
token in step 3.

**1b. Secure screen control.** The desktop helper took requests on a socket file, `agent.sock`. Any
program running as the same Mac user could connect and use Agent’s Accessibility and Screen Recording
permissions. Now the Rust device code in Agent.app starts the helper for the first screen action and
talks to it over a private connection, which no other program can open. One helper keeps running, since
it remembers the selected window between actions. After a crash, the next action starts a new one. The
lost action is never repeated.

Everything else stays in Agent.app: the connection, shell and copy. The helper stays separate because
it uses undocumented macOS functions that an update could break. A crash there should lose one screen
action, not the connection and running commands.

**1c. Delete old results.** The Mac and the service both save each call, so an app that lost the answer
can ask again. Nothing deletes them yet. Do this before step 2, which would keep pictures of people’s
desktops on a public server. A day after a call ends, delete its screenshot and output in both places.
Keep a small record of the call, so repeating it never runs it again.

**2. Move to a public server.** Run the service on a small Linux server with its own web address and
certificate. App screens switch to HTTPS, and each device proves the key it already has. Move the
service’s secrets out of the Mac Keychain. Replace the thread per connection and raise the
open-file limit, so idle Macs stay cheap. Limit how fast one source can create workspaces or open
connections. Creating a workspace still needs no account.

**3. Add sign-in and finish screens 10 and 11.** Build [client sign-in](#sign-in-a-client), then the
form and details screens on top of it.

**Later**

- An Admin deletes a workspace from the app. For now, delete its folder on the service host.
- Our own CLI. It could hold a key that never leaves the device, and give Claude Code and Codex
  their credentials through the local commands both support for that.
- Connectors in claude.ai and the Claude desktop app, which connect from Anthropic’s servers.
- A second server, for the [availability target](../../central-service.md#availability).

## How everything connects

Everything connects to the service. The service never connects to a device.

| From                     | Uses                   | Why                                                    |
| ------------------------ | ---------------------- | ------------------------------------------------------ |
| Macs with Tool access    | WebSocket, always open | The service must be able to send a command at any time |
| Claude Code and Codex    | HTTPS                  | They ask and get an answer                             |
| Mac and iPhone app views | HTTPS, from step 2     | Same. They keep today’s connection until then          |

Home routers block incoming connections, so a Mac dials out and stays connected while Agent is
running. Commands, screenshots and file copies travel over that one connection. After a drop, the
Mac reconnects with an increasing delay. Work already sent keeps its original ID. Fetch its result
after reconnecting and never run it twice. A Mac that is asleep or offline shows as offline.

On December 27, 2026, a test on the MacBook held 10,000 idle encrypted connections in about 100 MB
of memory, using about 1% of one core with a check-in every 30 seconds. Screenshots and file copies
pass through the server, so its data allowance should run out before its memory. Measure this again
on the real server.

Claude Code supports WebSocket for MCP only without browser sign-in, and Codex does not list it. Use
HTTPS for both. A command that outlasts its call returns its output so far, and `check` waits for the
rest. This keeps each call shorter than the time either app allows.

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
| 11  | Client details     | TODO     | Sheet over Clients. Choose an app and copy its commands, or compare the code and approve. Confirm deletion only for a paired client. Close or delete → 9.                                                                             |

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
the list, access changes, and confirmation. In Clients, capture the empty list, form, sign-in
commands, approval, expiry, paired details, and deletion. Reuse the same frame when paths meet.
Verify calls and rejection in the service tests. Keep candidate images pending requester sign-off.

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
  client sign-in commands.
- **Client form.** In the second Codex recording, controls stay above the keyboard while editing.
  Check that the client name and the next action stay within reach on iPhone.

## Client records

Approve a workspace device with the access on its invite. An Admin can later disable
Admin or Tool independently. Signing in a client does not enroll its computer as a device.

Each client has its own GUID and the name the Admin gave it, such as “Claude on MacBook”. The sign-in
commands contain the GUID, and the credentials from sign-in work only for that client. This is how
the service tells clients apart.

“Unpaired” means the client has no active request or login. “Pairing” means an app is waiting for
approval. Denial or expiry returns it to Unpaired. “Last seen” starts when pairing succeeds and
updates on each accepted call. The list shows the name and last seen time for paired clients. Show
clients that are pairing first, then sort by most recent contact.

Open an unpaired client to connect an app. Offer Codex and Claude, in that order, with Codex
selected. Show only the selected app’s commands beneath the choice. Put each command on its own line
in one block with an inline copy control, which copies them all. Never join commands with `&&`.

Open a pairing client to compare the four-digit code and check the app’s name and allowed devices
before approving. Keep the app’s name after approval. List one allowed device per row, in the same
order as the creation form.

The app reports its own name, such as “Claude Code”. It helps an Admin notice the wrong app asking,
but MCP does not verify it. Never use it to decide access.

The workspace service stores each client’s GUID, name, selected device GUIDs, reported app name and
last seen time. These records survive restarts. Deleting a client ends its pending request and
login at once, including on open connections. An Admin can immediately reuse the name for a new
client, which gets its own GUID and requires pairing.

## Sign in a client

Use the browser sign-in in the [MCP authorization spec][mcp-auth]. Claude Code and Codex both support
it. No secret is shown or pasted.

1. The Admin creates a client, chooses their app, and copies its commands. They hold the service
   address and the client GUID.
2. The app opens a browser page on the service. The page shows a four-digit code and waits.
3. The request appears under Clients. The Admin compares the code and approves or denies it.
4. The page returns to the app, which receives its credentials directly from the service.

Codex:

```sh
codex mcp add agent --url https://<service>/mcp/<client-guid>
codex mcp login agent
```

Claude:

```sh
claude mcp add --transport http agent https://<service>/mcp/<client-guid>
claude mcp login agent
```

Check these commands against the installed versions when building. An app that uses two clients needs
a different name in place of `agent` for the second.

**One login per client.** The first app to ask holds the client until an Admin decides or the
request expires. Tell any other app that the client is already pairing, or already paired. To
connect another app, create another client. Reloading the page shows the same code. Starting again
from the same browser replaces the waiting request and shows a new code, so a cancelled attempt does
not block the client for ten minutes.

**The code.** The service picks four random digits and preserves leading zeros. Bind the code to the
request and the client. Consume it on approval. Discard the request on denial, deletion, or expiry
after ten minutes. A service restart preserves the original deadline.

**Credentials.** The app sends a short-lived access token with each request and renews it with a
refresh token that changes every time. Store only hashes of both. Accept tokens only for the client
address they were issued for. Each refresh token works once. If a used one comes back, two copies of
the login exist and the service cannot tell which is real. End the login and return the client to
Unpaired, so an Admin must approve it again. Accept the previous refresh token for a short overlap,
since several sessions of one app can share a login and renew at the same moment. A login lasts
until it is ended or the client is deleted.

This is weaker than a device key, which is never sent. A copied login can work until both copies
have renewed.

**Spec requirements.** Serve sign-in over HTTPS and require PKCE. Match redirect addresses exactly
and allow only HTTPS or localhost. Show the redirect host on the page. Support Client ID Metadata
Documents. Support dynamic registration too, if the installed apps still need it. Keep tokens out of
URLs, command output, and logs.

[mcp-auth]: https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization

## Use a workspace’s devices

A client’s MCP address offers six tools. Four do the work: **state**, **shell**, **computer** and
**copy**. Two follow up on it: **check** gets the result of an earlier call, and **cancel** stops it.

```text
state()    -> { workspace, device_list: [{ id, name, online, tool_list }] }
shell({ handle, device, command, cwd, wait_ms, timeout_ms? })
computer({ handle, device, action })
copy({ handle, source: { device, path }, destination: { device, path }, overwrite, wait_ms })
check({ handle, wait_ms })
cancel({ handle })
```

All except state return `{ handle, status, output, error }`. The status is running, completed, failed,
cancelled, timed_out or interrupted. Interrupted means nobody knows how the work ended, so it is never
run again.

The app makes a new `handle`, a UUID, for each call. Sending the same call again returns the existing
work. A different request with a used handle is refused, and a handle works only for the client that
made it. `wait_ms` limits how long a call waits, up to 50 seconds. The work continues after that.
`timeout_ms` stops the command.

**State** returns the workspace name and the devices available to the client. For each device, return
its GUID, current workspace name, availability, and supported operations. Include selected offline
devices. Other clients and last seen times belong to the Admin’s client list. They are outside the
state response.

Other tools take a device GUID or name. Only a workspace Admin can rename a device in workspace
device settings. Enforce workspace-wide name uniqueness on enrollment and rename, including
concurrent updates. Every client referring to that device by GUID sees the new name on its next
state call.

Share the implementations of these tools with built-in conversations. Conversation settings
determine their allowed devices. On every operation, check the client’s selection, current device
membership, Tool access, and local device permissions. Check both endpoints for file copy. An Admin
adding a new device to a workspace does not expand existing selections. Defer changes to
conversation controls.

## Build and verify

The earlier native form and service both require a device selection. When implementing the reviewed
form, allow an empty selection in both places. Keep the Tool access check for every selected device.

**Step 1**

1. From Claude Code and Codex, read state, run shell, capture a desktop, and copy a file.
2. Block incoming connections to the MacBook and repeat. Record how long each call takes.
3. Drop the MacBook’s connection during a command. It reconnects, returns the result, and the command
   ran once. Check that an offline Mac is reported as offline.

**Step 1b**

4. From Codex, take a screenshot, click, type, paste and drag on the MacBook through the mini.
5. Stop the helper during a command. The command finishes, and the next screenshot works.
6. Quit Agent, then force it to quit. No helper is left running, and `agent.sock` is gone.

**Step 1c**

7. Give a saved screenshot and a saved command an end time over a day ago. Both results disappear from
   the Mac and the service. Repeating each call runs nothing and says the result has expired.

**Step 2**

8. Turn Tailscale off on every device. Create a workspace, join it from the iPhone, and repeat step 1.
9. Hold thousands of idle connections on the server. Record memory and processor use, then restart
   the service and check that every Mac reconnects.
10. Check that the limits on new workspaces and connections stop one source without affecting others.

**Step 3**

11. Test in disposable workspaces. Verify the first flow on Mac and iPhone without a model account.
12. Check the empty client list, create the first client, and verify the populated list. Sign in from
    a computer without Agent.app. Test denial, expiry, a cancelled attempt, a second app during and
    after pairing, and deletion during pairing.
13. Try an excluded device with each tool and as each copy endpoint. Check the separate device
    selection for built-in conversations.
14. Use two clients from one app. Check independent names, device selections, and approvals. Run
    state on one and verify that only its last seen time changes.
15. Restart the service and the app. Delete one client and retry on its open connection. The other
    still works. Recreate the deleted name and verify that the old address fails. Rename a shared
    device and verify that every client sees the change.
16. Reuse an old refresh token and verify that the client returns to Unpaired. Renew from two
    sessions at once and verify that both keep working.
17. Check pages, command output, failure messages, and logs for credential exposure.
