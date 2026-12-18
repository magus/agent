# Workspace settings

## Context

Screen 06 lets an Admin rename a workspace and replace its secret key.

## Decisions

Reuse the three-second delay and two presses from screen 02. Keep pending requests intact.
Use a distinct `replace_secret_key` command so older services cannot drop requests by mistake.

Group Workspace, Workspaces and Workspace settings together in the gallery.
Keep the acknowledgment neutral. Use red when the next press will invalidate the old key.
Dismiss the iPhone keyboard before capturing the edited name without saving it.

## Changes

- Added Admin-only renaming and connected key replacement to both Apple apps.
- Shared the key generator, copy control and confirmation button with screen 02.
- Added six gallery states per platform and a service test for pending requests.

- Added the destructive role to the final replacement button on both platforms. Updated the
  wireframe to reserve red for the press that replaces the old key.
- The iPhone test dismisses the keyboard by tapping outside the editor. It checks the keyboard
  is gone and the checkmark is enabled before capturing the draft.
- Grouped the three Workspace flows without changing their test names or reference paths.

- Noah approved all 12 screen 06 images. Copied them into the reference tree and marked
  the plan approved. Verified all 12 copies byte for byte before the next run.
- The name editor keeps the draft separate from the saved name. Submitting the same trimmed
  name exits edit mode locally. The UI test saves an unchanged name before the first real rename.

## Verification

- The sandbox blocked the test socket. All eight workspace service tests passed with socket access.
- The first suite exited 1. The non-UI tests and iPhone settings flow passed.
  Mac could not type immediately after pressing the pencil. The field now requests focus
  after SwiftUI installs it. The focused Mac test passed and exited 101 for six new images.
- The next suite passed 119 non-UI tests and 17 interactions. It exited 1 with 12 new captures.
  All 50 existing references matched.
- Verified MacBook fbd385de7690c37dd733845fc029322ee7946c66 and Agent Manual
  3985b82541b7048d7ad91f5997f28f8657b5e114. The MacBook executable matched the VM.
- Added a final check that the copied replacement matches the verifier saved on disk.
  Both platforms passed this check. The final run took 150 seconds. All 119 non-UI tests
  and 17 UI interactions passed. The command exited 1 only for six new images per platform.
  The 50 previous references matched. Gallery freshness, cargo fmt and git diff checks passed.

- After review edits, verified MacBook fb2c15dd85898b9f0d33eec32a319e08e2ebe9a3 and Agent Manual
  8fad9b381ba1171cf9641d6472e2292aab0aa607. The VM and MacBook executable hashes matched.
- The first refresh exited 1. Both Settings flows passed. The iPhone Join toast position
  assertion and the Workspaces swipe assertion failed. Seven iPhone captures were missing.
  Checked the new Settings images. The edited name is visible without the keyboard.
- The rerun passed all 17 interactions. All 62 captures are current. The 50 approved images
  matched. The command exited 1 only for the 12 new Settings images awaiting review.
  Confirmed the Workspace section contains Workspace, Workspaces and Workspace settings.

- Inspected the shared service through SSH. Its December 11 build lacked the rename and key
  replacement commands. The service device list worked on the mini. Neither Mac had a desktop
  listener on port 47321. The MacBook client command currently displays help.

- The post-approval suite exited 1 on the intermittent iPhone picker swipe assertion at
  WorkspacesTests.swift line 54. All 119 non-UI checks and 16 of 17 interactions passed,
  including the unchanged-name checks on both platforms. All 62 references matched and
  gallery freshness passed.
- Verified MacBook 88588dddf333b0a442df6f2f4cd9241098f82cff and Agent Manual
  d89c7877ba0da958bb7df176440312570f0fd042. The MacBook executable matched the test VM.

- The focused iPhone Workspaces rerun exited 101 at the same swipe assertion. All three
  picker captures matched. This is the open screen 05 issue.

- With Noah's approval, stopped the Mac mini service and backed up its data and launch
  configuration in ~/Applications/AgentService/backup-2026-12-18-01-27. Installed the signed
  build at ~/Applications/AgentService/agent. The running process and login configuration
  use that path. Its SHA-256 matched the MacBook build. The desktop executable was unchanged.
  Device listing passed and the MacBook connected to port 47322. Rename and key replacement
  were tested in isolation only. No live workspace was changed.
- Removed the temporary backup after verification. Also removed the unused December 11
  update folder and 11 obsolete service builds on the mini. These totaled about 179 MiB
  including the backup. Verified that AgentService contains only the executable and the
  same process still listens on port 47322. Found no other Agent deployment backups in
  the application, support and temporary locations checked on either Mac.
