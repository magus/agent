# Workspace linking

## Context

Link devices through an admin request or a secret key. Preserve current workspaces during rollout.

## Decisions

Use one access form for links, public IDs, and keys. Macs can offer Admin and Tool independently.
The iPhone currently has no device tools after the direct copy endpoint was removed.

- Use the approved Agent bundle ID for every test and release build. The first Mac review build
  used a different ID and triggered an unnecessary Computer Use prompt.

- With no chat workspace selected, present Workspace directly as onboarding. Dismissing a sheet
  just to reopen it served no purpose.

- Show Tool access on iOS as a disabled switch. Explain that Agent has no tools that run locally.

- Show granted and requested permissions by their names, Admin and Tool. Descriptions belong
  where a person chooses access or confirms a consequence.

- Manage this device alongside other linked devices. Removing local Admin access also clears
  its local chat state. Keep the offline removal and last-admin recovery paths.

- Call the workspace share action “Invite device”. Opening the public link starts the access
  form. The recipient sends a request and an admin decides whether to grant it.

- An invite for an already-linked device should show its access until the user dismisses
  the result or chooses Open workspace. Keep a real
  request pending when the sheet closes. Cancel only when the user chooses Cancel request.

- In the invite result, identify the workspace, show that this device is already linked, and
  offer Open workspace only when it would switch workspaces. Prototype a compact iOS sheet.

## Changes

Replace the manual code exchange with a workspace-scoped request list and requester status.

- A long runtime directory exposed a raw socket error in the startup banner. Use a short private
  socket path when needed and show startup failures once, with retry and diagnostic logging.

- The iPhone put Open Workspace inside the conversation detail before a workspace was selected.
  Back opened an empty Conversations list. Agent now waits for the first client snapshot and
  creates the chat navigation only when a workspace is selected.
- Admins can review pending requests in Workspace. The requester receives the decision automatically.
  Opening a workspace link fills the public ID. Using the secret key skips admin approval.

- First launch and Settings use the same two workspace actions. Their icons, row sizes and
  labels now align. The initial page uses the iPhone’s large navigation title. Settings keeps
  its dismissible sheet.
- Claude Opus 5.5 Medium reviewed the reported screenshot. It chose Link correctly but flagged
  the prominent Create button as an invitation to accidentally create a second workspace.

The service saves link requests, decisions, and device grants in the same registry. A restart
preserves a pending request’s original deadline. Decisions remain available after the approval
window. A returning client checks its current grants if the request is missing or expired.

Both sides display the remaining approval time from a deadline supplied by the service.
The requester saves it when the request starts so reopening the screen preserves the countdown.
Removed the physical-phone chat and tool check from TODO. The earlier simulator run exercised
the shared chat and ran a real tool on the mini; this flow uses no hardware-specific feature.

## Verification

- The service regression checks that creation, a duplicate request after a service reload,
  requester status, and both admins’ inboxes report the same deadline.

- Tested restarts before and after approval and denial. Tested reading the decision after the
  approval window and expiry of an undecided request. The existing UI already distinguished
  expired requests from denials. Claude Opus 5.5 Medium identified the separate case of a phone
  reopening after the decision window.
- Tested one Mac identity with Admin and Tool in A and Tool in B. After removing Tool in A and
  reloading, the native chat client opened A and could not open B. Only B retained tool access.

- The enrolled iPhone simulator showed Device already linked and Access, Admin after opening
  its invite. The sheet stayed open until Open workspace was tapped, which opened chat. For
  another workspace it showed Waiting for approval. Closing and reopening Workspace preserved
  that request. Cancel request returned to the Workspace menu. All 84 Rust tests passed,
  including the regression that requesting an existing grant leaves the admin inbox empty.
- The iOS build reads UIDevice.current.name and lacks Apple's user-assigned device name
  entitlement. Devices lets the user edit the Agent name manually.

- Opened Workspace on the linked Device Hub simulator. Invite device displayed the admin
  approval note and opened the system sharing controls.

- Claude Opus 5.5 Medium identified that the old list named Admin only in the removal button.
  The linked iPhone simulator now read “Access, Admin” for each enrolled device. Opened and
  canceled the local Admin removal confirmation. The grant remained visible. The Workspace
  menu had one route for managing grants. The offline removal path was retained in code and
  was not exercised in this UI check.

- On the Device Hub iPhone, both the request and secret-key forms exposed Tool as off and
  disabled, with the reason visible below. Installed the iOS update on the personal iPhone
  in the background.

- All 84 Rust tests passed, including concurrent decisions, key rotation, grant isolation, and a
  long socket path. Rust formatting and Clippy passed.
- Verified full-screen onboarding on a fresh Device Hub iPhone in dark mode. Link workspace
  opened access choices. Back returned to Create workspace and Link workspace. The root had
  no Close or Back control. On a linked simulator, Back showed the existing conversation 24f4e115.
- Tested cold and warm workspace links on Mac and iPhone. Denied and then approved a simulator
  request from Mac. The iPhone received both decisions and opened the existing chat after approval.
- Linked a fresh simulator with only its disposable workspace key. It approved the Mac for Tool
  access only. The Mac kept its current chat workspace. Restored the original MacBook workspace.
- Claude Opus 5.5 Medium reviewed the link forms. It identified Request access as the first action
  and understood the Mac Tool grant. Its Mac screenshot showed the old startup error. Verified
  the final build can open a link directly. The different IDs in the review images came from
  different test workspaces. Opening the same link populated the identical ID on both platforms.
- Verified the running MacBook app and desktop helper, and the mini app, agent service, and desktop
  helper, against the signed build. Installed the signed iPhone build in the background.
  Interactive iPhone checks used simulators.
- The original workspace retained its ID, key verifier, three device grants, and ChatGPT sign-in.
  All 70 stored files across its 41 chats matched their pre-update hashes.
