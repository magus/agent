# Workspace devices

## Context

Screen 07 lets workspace Admins invite devices, respond to requests and edit member names
and roles on Mac and iPhone. It follows the Devices wireframes and the approved Workspace.
The name jumped when the pencil opened the editor. After reviewing the preview, the user
asked to apply the shared timing to the native row as well.

## Decisions

- Use text-only badges for the roles a device has or requests. In a trial with filled and
  outlined buttons, the reviewer identified Tool correctly but expected Admin to replace it.
  Use separate switches for the two independent choices in Edit and Invite. Leave their
  tint to the system, as in Mac Settings. The captures show blue on Mac and green on iPhone.
- Share `.dialog_body` across the Secret key screen, dialogs and sheets. Use 15 pt text on
  Mac and the standard body font on iOS. Name both platforms explicitly so a new platform
  requires a font choice. Keep the compiler error short and name the missing definition.
- Keep membership separate from Admin and Tool. A device can have neither role. Start new
  invites with Tool selected. Replacing a lost key and removing the last Admin are separate
  decisions. Both use the key flow from Settings.
- Check the reviewed name and roles before saving them together. Number duplicate names on
  enrollment, reject duplicate edits and keep the chosen name when a device rejoins.
- Count service contact in the last 60 seconds as connected. After a restart, show Offline
  without a timestamp until the device makes contact. Keep the current edit through an outage.
- Keep the wireframe’s Approve link and ×. Independent review found Approve easily but flagged
  that × could mean dismiss. Identify the action and device on hover or with assistive technology.
- Keep the name, status and pencil in place. Reveal the switches below. On Mac, select the
  name when the row finishes expanding. On iPhone, wait for a tap before opening the keyboard.
  A second review flagged the faint field and unclear save step. Outline the field and fill
  the checkmark circle when the draft changes.
- The 250 ms opening and 200 ms closing felt too fast. Use the app’s `.interaction` for
  opening and closing, including the field and icons, without speed or duration overrides.
  The row feels nearly in place at 200 ms and settles at 400 ms without overshooting.
- Noah approved screen 07 and all 38 Devices references. The seven approved Mac dialog
  references went with the body text changes.

[Ridd’s demo](https://x.com/ridd_design/status/2123484229543854351) shows the soft close.
[Derek Briggs’s timings](https://x.com/PixelJanitor/status/2123512999810089444) distinguish
how long the motion feels from the duration to use in code. The other curves are for reference.

| Curve              | Bézier control points  | Perceived | Duration in code |
| ------------------ | ---------------------- | --------: | ---------------: |
| ease-out           | `(0.2, 0.8, 0, 1)`     |    200 ms |           400 ms |
| ease-out-spring    | `(0.1, 1.25, 0, 1)`    |    200 ms |         1,000 ms |
| ease-in-out        | `(0.2, 0.2, 0, 1)`     |    400 ms |           800 ms |
| ease-in-out-spring | `(0.25, 1.25, 0.1, 1)` |    400 ms |         1,500 ms |

## Changes

- Wired Workspace → Devices for Admins. Added pending requests, status, inline editing,
  removal confirmation and role-specific QR codes and links in `shared/screens/devices/`.
  Reused the Settings sheet, key replacement, copy button and error toasts. Retrying clears
  the old error. Losing Admin returns the viewer to Workspace.
- Adapted rows to long names and larger type. Stack Pending and Approve when needed. Limit
  symbol size in fixed tap targets and center the wrapped role removal label.
- Extended the service’s Admin list with the viewer, workspace, requests and contact times.
  Added device edits in `workspace_devices.rs` and connected the apps to these operations.
- Updated the device linking and workspace access guides. They still pointed to Linked devices
  and said an iPhone could only hold Admin.
- Added five shared Mac and iPhone cases with an isolated service. The empty preview simulates
  no members since the viewer must be an Admin. Capture Workspace before opening Devices.
  In the iPhone Settings test, wait for the keyboard before tapping a moving Save name button.
- Put Devices before Settings in the Workspace gallery section to match the buttons.
  Use “Settings” for the group and its first capture to match the screen title.
- Marked Devices as Approved in the [workspace plan](../docs/plans/workspace-clients/README.md).
- Match Pending to member row spacing and keep the full Approve target. Wrap long device names.
  Share the body style across Join, Secret key, replacement and removal. In Caution, call
  the field “Secret key”, put removal first and offer “Replace secret key” below Cancel.
- Kept one header in `DeviceRow` while editing. `DeviceNameField` shares the name’s baseline.
  Crossfade the pencil, checkmark and role labels. Expand the access controls under the status.
  Highlight the checkmark for valid changes only. An unchanged submission closes the editor.
- Use the shared `.interaction` animation when switching editors. Reduce Motion keeps the
  header fades and skips the expansion. Removed the preview’s separate fade durations and slider.
- Updated the Mac mini’s separate workspace service in `~/Applications/AgentService/agent`.
  Left the desktop app and login configuration in place. Removed the temporary rollback
  copy once the new service responded and the workspace registry matched.

## Verification

- Walked both wireframes in sandboxed Chrome. Compared the Mac row and the reference at
  the same scale. At 240 and 540 points, long names, Japanese and Arabic fit the Mac rows.
- Lint passed. The non-UI command passed 130 tests, with one ignored. Tests cover concurrent
  edits, role checks, key mismatch, recovery, persistence, ordering, expiry and name limits.
- Early focused runs exited 101. Saving could crash when SwiftUI read a cleared draft.
  Each row now owns its draft. An initial missed Mac warning passed on repeat. Both platforms
  decoded the four invite combinations and checked which link reached the clipboard.
- Early gallery runs exited 1. The iPhone test captured Devices in place of Workspace
  and missed the Settings checkmark as the keyboard opened. Both passed after the test fixes.
- Centering all disabled labels changed three letters in four iPhone Join images. A trial
  with two layouts stalled twice (exit 101). All 501 samples in the first diagnostic showed
  `JoinKeyInput.updateUIView` at `setEnabled:`. Centering only the role removal actions
  restored all 11 focused Join comparisons without changing timeouts or the secret key field.
- The largest iPhone text size exposed assumptions about visible QR codes, drag distance
  and cursor position. Scroll to the link, drag the grabber toward the bottom of the screen
  and select the entire name before typing. All five cases passed again at the largest size.
  The command exited 101 for missing references. Restored standard text for the gallery.
- On Mac, 181 pixels varied in the device name behind the incorrect key warning.
  Stopped disabling the editor while the sheet already blocks it.
- Before the access and typography review, all 15 Mac and 13 iPhone cases passed.
  All 65 earlier references matched. `tests/run.sh gallery` exited 1 for the 38 new
  Devices images. Focused runs passed all five tests per platform and exited 101 for the
  same missing references. All 38 files matched the paired run byte for byte.
- Rebuilt the gallery after changing its labels and order. All 103 captures and their
  comparisons stayed identical. The freshness check, lint, two Rust tests and three viewer
  tests passed. Checked the board, picker and keyboard navigation at phone and desktop widths.
- The first review run exited 1. Neither platform could find the field by “Secret key”.
  With the same explicit accessibility label as Join, both tests verify, replace and reenter
  the key. Both check that Approve still has a 44 pt target and that removal comes first.
- With native switches, all 15 Mac and 13 iPhone app tests passed. Lint and the device list
  test passed. The gallery command exited 1. It reported 38 new Devices images, four Mac
  Join changes and three Mac key replacement changes. All seven differences are inside
  the dialogs where the larger text changed their size. The other 58 references matched.
  Verified the gallery is current and opened the paired captures in sandboxed Chrome.
- Rechecked all five Devices cases with the new switches at the largest iPhone text size.
  They passed, including opening the replacement link below Cancel. The focused command
  exited 101 for missing references. Long error toasts still end in an ellipsis at this size.
- Before the fix, the name moved 11 pt left on both platforms, 9 pt down on Mac and
  11 pt down on iPhone. The whole row switched instantly.
- In sandboxed Chrome, checked the preview from 320 to 1,440 px. The name, status and button
  held their positions, including with 64 characters. The press now scales only the icon.
  Repeated the touch check with the whole preview visible after one missed tap. Save, discard,
  rapid reversals and Reduce Motion also passed at 400 ms. In both layouts the next row
  moved 80% by 80 ms and 96.7% by 200 ms in each direction. Rechecked those timings
  with one curve for the whole preview.
- Checked all four reference timings against Briggs’s post. The curve and duration in
  `shared/interaction.swift` match the preview’s default for row movement.
- The first native recording exposed clipped field and switch edges on iPhone. Widened the
  clipping area and verified both outlines. On Mac, selecting the text at the start hid about
  200 ms of the motion in two recordings. Waiting for SwiftUI’s completion callback restored
  the intermediate frames on both the first open and the second.
- Five focused Devices cases passed per platform, including the new button position and
  unchanged submission checks. The commands exited 101 for 19 missing references each.
  Both initial lists matched the earlier focused captures pixel for pixel. The name and
  status kept their baselines. The device model test and five lint tests passed.
- After the motion fix, all 15 Mac and 13 iPhone UI cases passed. Switching rows and
  returning to the first one restored its original name and access. Both initial Devices
  images matched the previous gallery pixel for pixel. Eight editor states per platform
  changed. The gallery check passed for all 103 captures. The run still failed comparison
  for 38 new Devices captures and the same seven earlier Mac differences. The difference
  counts and regions for those seven did not change.
- Before importing the approved captures, the gallery freshness check passed. Verified all
  103 capture hashes and all 65 original references. Copied the 45 approved images and checked
  each against the reviewed file byte for byte. Left the other 58 references unchanged.
  After the import, `gallery.py check` exited 1 because the report compares against the previous
  references. No new capture run was requested during staging.
- Verified the dialog font rename left the font choices and other code unchanged in all five
  files. Swift parsed them and checked the font definition with both the Mac and iPhone SDKs.
- With explicit platform checks, Swift accepted `.dialog_body` for macOS and iOS. A tvOS
  check produced the requested error, `unsupported platform dialog_body`.
- Verified Agent and its desktop helper on the MacBook and Agent on the Agent Manual simulator.
  All three executables matched the gallery inputs byte for byte. MacBook signature
  `8292d0649656d83abadadc9a5cf95953228bf227`, Agent Manual
  `28aca8e27327e2f542da89b5cf99eb56acb66818`.
- Confirmed that the mini still ran the December 18 service. All 11 focused workspace service
  tests passed. The development build matched the current sources. The sandbox rejected
  signature verification. macOS verified the service and full app outside the sandbox.
- Found no active work or unfinished tool requests in 48 conversations. The new service
  answered in two seconds. Verified its running executable, signature, listener on port
  47322 and matching SHA-256 `bd841ed832353f3831f8cd733a87aeee67a122201b0bba43a531c162de14aa63`.
  The workspace registry, login configuration and desktop app executable were unchanged.
  Only the installed executable remained in the service folder.
- On the MacBook, opened Workspace → Devices against the live service. The list, editor
  and both role switches loaded. Closed the unchanged edit without saving. Changes to names
  and permissions were tested only with isolated workspaces.

## Follow-ups

- Clients is still a placeholder on Workspace until screen 09.
