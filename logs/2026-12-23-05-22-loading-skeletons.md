# loading-skeletons

## Context

Noah wants the Welcome buttons, Devices list and invite code to hold their shape as they
load. He asked for gray squares or a random QR code. He also asked when the Welcome
placeholders appear and wants Escape to leave the Mac greeting playing while workspaces load.
The gallery had missing screens and unexpected differences. He asked for a fresh run with
the three loading states captured under Reduce Motion.

## Decisions

- Noah approved three commits for the loading UI, gallery and Mac greeting. He shortened
  the first title to `loading skeletons`. The test runner’s retry policy stays unchanged.
- Noah flagged the hour spent waiting for the proposal. Share proposals after focused
  checks and report longer checks separately.
- Keep the approved resting screens and their references intact.
- Wait for XCTest to finish each check before returning its service reply. A simulated
  tap alone used most of the original invite delay on iPhone.
- Keep progress feedback for actions and credential checks. Those controls already have
  content and keep their size.
- Show the Welcome placeholders only while the first workspace check is pending and
  the greeting is inactive. This includes Reduce Motion, VoiceOver and the fallback
  when the animation fails. Otherwise, the pearls keep circling until the reply.
- Keep the previous device list during background refreshes.
- Keep the white QR tile steady. Only its gray center pulses. The first version dimmed
  the entire tile, which made a large bright area flash on dark screens.
- Use a fixed grid of gray squares. It contains no link. The system symbol had oversized
  corners, so the new corners match the real code. A design review flagged a possible
  early scan. Keep the copy icon dimmed and the field disabled.

## Changes

- Added `LoadingSkeleton` to the shared Apple client. Each group has one accessibility
  label. The pulse uses `.interaction` over one second each way. Reduce Motion stops it.
- Matched the two Welcome buttons and the two-line device summary with and without a
  role badge. Both screens use the usual 400 ms fade when their contents arrive.
- Reserved the final QR tile and copy field sizes. `InviteDevice` renders each code
  once off the main queue. The code and link appear together if the roles still match.
- Replaced the gray block with a hand-drawn grid in `InviteCodeSkeleton.swift`.
- Added slow list and invite replies to the Devices UI fixture. XCTest checks that the
  list has no active controls, the switches stay in place, the old QR and copy action
  disappear, and a failed role change restores the matching link and code.
- Added six new references under Welcome and Devices. Run `tests/run.sh mac loading` or
  `tests/run.sh iphone loading` to check them. The scenario uses the real Reduce Motion
  preference in the disposable test devices and restores motion even on failure.
- The service reads each check's signal from the current XCTest container. The iPhone
  runner can move when XCTest launches, so resolve the path after launch.
- Removed the Mac greeting's Escape handler and the keyboard focus it needed. The
  Mac tests now wait for their screens. Welcome checks both Escape and a click.

## Verification

- `tests/lint/run.sh` and the final `tests/run.sh 4` passed. Each round passed 129
  local tests and matched 40 Mac and 39 iPhone captures. `gallery.py check` passed.
  Checked every published image and its URL. All six loading captures matched byte
  for byte. The 73 original references and comparison limits are unchanged.
- The new Mac test failed with the old shortcut and passed after its removal.
  A separate recording held the workspace reply until after Escape. The old app
  exposed the placeholders. Now the pearls keep circling and the greeting finishes.
  Escape still dismisses the invite and Settings sheets.
- In a disposable VM, recorded the transition to the real code on Mac and iPhone.
  The loaded list and both invites matched the approved PNGs byte for byte.
- Verified the largest iPhone text size in light mode. Long and multilingual names
  wrapped and scrolled. Both Welcome buttons and the scrolled invite stayed in place.
  Frames of each loading state matched with Reduce Motion enabled.
- Measured the first three row dividers in the test workspace and the edges of the QR
  tile. Their loading and loaded positions matched on both platforms. A frame of
  Welcome briefly lost both placeholders. Switching to a shared stack kept the button
  shapes visible throughout the fade on Mac and iPhone.
- Both platforms ignored a late failure after switching roles and switching back.
  An initial invite failure closed the sheet. The first iPhone check sampled mid-slide.
  Both let me retry after dismissal. Slow refreshes kept the existing rows usable.
- Earlier runs missed iPhone confirmations and showed three small Mac Join differences.
  Mac window setup also failed, and the host stopped one run to stay responsive.
  One overloaded VM missed ten captures. Its recordings showed that Save left the iPhone
  editor open and the name field cleared too late. A fresh `tests/run.sh gallery`
  and all four repeat runs passed with the same assertions and timeouts.
- Core Image decoded eight test links rendered off the main queue. At 2× and 3×, it
  detected no code in the gray pattern. Vision also found no code in either loading
  screenshot and one working link in each of the four finished invite screenshots.
- The installer verified the MacBook app, desktop helper and Agent Manual. The Mac
  executable matched all four VM runs. The live Devices check passed before the gray
  grid change. Automatic review declined a repeat click to protect window focus.
  Tested the updated flow in the VM. No physical iPhone or Mac mini service update.
- Checked all 40 files. The three patches pass `git apply --check` in order.
  Split the loading checks and the Mac launch change in `DevicesTests.swift`.
- Recorded the greeting and loading states for review.
  See the [Escape comparison](../.scratch/2026-12-23-05-22-loading-skeletons/escape/escape.mp4)
  and the loading states on
  [Mac](../.scratch/2026-12-23-05-22-loading-skeletons/review-current/mac.mp4) and
  [iPhone](../.scratch/2026-12-23-05-22-loading-skeletons/review-current/iphone.mp4).
