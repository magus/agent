# Passwordless workspaces

## Context

The prototype shared one conversation store and ChatGPT connection across approved clients.
The [workspace access guide](../docs/workspaces/README.md) defines how one service
can host independent owners. Preserve Noah’s existing conversations on the mini.

## Decisions

- Workspace is the product name, including for a single device. Its public ID grants no access.
  Each installation proves possession of its own key and can have Admin access, Tool access,
  both, or neither. The recovery key enrolls a new admin and can be replaced.
- Link device shows the requested grants before approval. Tool setup initially selects only Tool
  access. The service owns workspace permissions. Targets authenticate the service, check the
  destination, and enforce their own tool and OS permissions.
- The configured service ships as a public address and certificate in each local build. A new
  installation can contact it before linking. Creating a workspace on the shared host requires
  operator admission. Existing workspaces require an admin’s approval or the owner's recovery key.

## Changes

- Replaced the implementation checklist with the workspace access guide.
  Updated the central-service guide to use workspace enrollment.

- Added workspace routing, independent provider credentials and stores, device link requests,
  recovery, rotation, and revocation. The registry records the approving device, device names,
  recoveries, and removals. Tool and transfer requests check current grants.
- Added Mac and iPhone flows for creating, joining, recovering, linking, and leaving. Offline
  departure clears local chats and marks revocation pending. The client retries when the service
  returns. Message retries, pending conversation creation, drafts, and image caches use the
  workspace connection. The ChatGPT sign-out confirmation identifies the affected workspace.
- Migrated the existing store in place. The owner workspace uses the existing conversation paths
  and ChatGPT Keychain item. Its public ID is bf678176-e789-4137-bb41-564d9341c61c.
  The operator retained the previous mini bundle, service directory, and manifest in
  ~/Library/Application Support/AgentMigration/2026-11-27-workspaces/before.
- Opening an older screenshot resolves its saved filename inside the restored chat directory.
  This also works when a replacement host uses a different home directory.
- Claude Opus 5.5 Medium reviewed the actual iPhone simulator onboarding screen and a redacted
  live Mac roster in fresh desktop sessions. Replaced the generic onboarding button with direct
  choices. The roster now names what each device can do and uses “Remove chat and admin access…”.
  Its disclosure control keeps the full device ID available.

## Verification

- Rehearsed migration and restoration on a copy. All 74 service files matched the archive by
  SHA-256. Retrying before and after publication preserved the data. A different migration or
  unknown first admin was rejected. Before live migration the service was stopped with no running
  chats. All 73 regular data files, excluding the service log, matched the final stopped snapshot.
  All 41 chats and 11 JPEGs were preserved. The MacBook, mini, and previously linked iPhone 17 Pro
  retained their exact grants. Only the two Macs had Tool access.
- The MacBook listed all 41 chats and both Mac tool targets. Its native app opened an old capture
  in the screenshot viewer. The workspace returned the same 505,417 bytes as the backup. An
  existing deploy-check chat accepted a MacBook message and recorded a completed hostname call
  on the mini. Agent replied Joahs-Mac-mini.local. After restarting the service the model check
  returned 1989 using the migrated ChatGPT connection. The mini also served a desktop window list.
- On the Mac permission-review build, loaded file identities matched the installed executables
  for the MacBook app and desktop helper, and the mini app, service, and desktop helper. Verified
  the revised access descriptions in the actual Mac roster. Automatic approval review declined
  uploading the binary to Apple for notarization. Local signing, verification, and launch worked.
  It also declined a coordinate click on the live mini’s removal control as ambiguous. Reviewed
  the roster and tested revocation on disposable devices instead. The mini retained both grants.
- Separate owner invitations and device certificates exercised the actual TLS routes before and
  after a service reload. A second owner could not read the first owner’s chat or attachment,
  retrieve or stop its jobs, change its provider or approve devices into it. A tool-only target
  could register for its own workspace and could not list chats. Signing out a second disposable
  provider left the first account intact. A disconnected test target regained connectivity after
  revocation and received no queued job.
- A surviving device approved a replacement in the service test. A clean installation recovered,
  rotated the key, and revoked a former admin. The old key failed after reload. Client departure
  while the host was unavailable cleared cached data and retained a pending removal. Reconnect
  confirmed service-side revocation. A replacement listener with the original disposable service
  identity and copied workspace data served the saved chat and attachment to its owner and
  rejected revoked and unrelated devices.
- The first signed workspace build was installed and launched on the physical iPhone 18 Pro.
  Its container had no saved service selection. The retained iPhone 17 Pro grant is a distinct
  installation. Device Hub showed the physical phone in use; Noah was asked to leave Agent open
  when it becomes available.

- The reviewed build passed all 83 Rust tests. Clippy passed with warnings treated as errors.
  Verified the Mac app, mini service, and desktop helper against their loaded executable inodes
  and SHA-256 digests. Digest prefixes were 39bba38feef1af46, 95055774c7550bf2, and
  de73f3521f3cdfc8 respectively. The reviewed iPhone build installed in the background on the
  physical phone. The previously linked iPhone 17 Pro simulator also ran the reviewed build and
  selected the original workspace from its saved identity. The temporary 17e simulator returned
  to its original shutdown state.
- A third Claude Opus 5.5 Medium review used the empty iPhone recovery form. The reviewer could
  not tell whether the lost Mac would keep access. Added the scope of recovery and directions
  for removing the lost device or replacing the key. Verified the revised text in the iPhone UI.
- Created disposable workspace 4a0743da-c3ca-42ed-bd43-f66ea4b7fb9d on the live service for
  the device-loss drill. It started empty with no targets or provider and rejected a request for
  a known migrated chat. After restart, only its one drill chat appeared. The original workspace
  still listed all 41 chats and both targets, and successfully made a ChatGPT model call.

The physical phone launched Agent with activation disabled. Its running executable was inside
the same installation directory that CoreDevice returned when installing the reviewed bundle.
This verifies the running build independently of workspace enrollment.

Noah authorized Device Hub simulators for interactive iPhone testing. Updating his physical
phone is welcome. Testing on it requires his explicit go-ahead. The 17 Pro simulator opened
a historical 3600 × 2338 capture and continued the MacBook’s migrated deployment-check chat.
The Mac app displayed the simulator’s message and the reply Joahs-Mac-mini.local. The original
Mac then enrolled the simulator as an admin in the disposable workspace.

With the original Mac Agent app and helper stopped, the 17 Pro approved the fresh 17e
installation for Admin access only. The replacement opened the pilot’s Device recovery drill
chat. The service audit identified the 17 Pro certificate as the approver. Both Mac processes
remained absent until the drill ended. The MacBook and 17 Pro returned to the migrated workspace,
and the 17e returned to its prior shutdown state.

The pilot exposed a sign-in error from the model picker on a workspace with no ChatGPT account.
The service now returns an empty picker for that workspace. The client checks again while the
list is empty so it can pick up a later sign-in. Verified the pilot chat opened without that
error on the updated simulator. All 83 Rust tests passed, including the signed-out options check.
Clippy passed with warnings treated as errors.

Verified the final MacBook and mini app and helper executables and the mini service by their
loaded file identities. Final SHA-256 prefixes are 6d41749f8c91b47d for the app, 3efdf6baac507576
for the helper, and 1bad29004e336d95 for the service. The migrated model connection and mini
window list worked after restart. Both simulators ran the updated build. CoreDevice confirmed
the same release installed on the physical phone. It was used only as an installation target
after Noah requested simulator-only testing.
