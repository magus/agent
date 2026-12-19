# iPhone Join after Home

## Context

XCTest sometimes waited 60 seconds on return from Home and twice more during the next
tap. It missed the failure toast. Keep the five-second toast deadline, full-screen
stability checks and approved references. See the [Tahoe gallery log](2026-12-16-02-18-tahoe-gallery.md).

After seeing Join with a slower reply, Noah asked to disable the field while waiting.
Show progress inside the field or remove the spinner.

## Decisions

- The same wait can happen without Home. On keyboard dismissal, SwiftUI started
  383 ms fades on the field and spinner. Their layers disappeared before the next
  frame. XCTest does not identify the missing animation, so this is a likely cause.
- Keep automatic keyboard dismissal, both Home trips and real taps. Pressing Return
  dismissed the keyboard earlier but skipped the path that failed.
- Both apps share this form. Keep the existing spinner at the end of the input so waiting
  for a reply does not add a row. Keep the method switch available to cancel a lookup.
- On iPhone, disabling a secure field closes the keyboard. iOS then clears the whole
  field on the next edit. Replaced a trial app-wide editing observer with a native field
  that handles corrections and Paste only in Join.
- Repeat the failing test directly as Noah requested. Use `tests/run.sh iphone join_workspace`
  or `tests/run.sh mac join_workspace`. Repeating the full suite slowed diagnosis and
  included failures on other screens.

## Changes

- In [JoinWorkspace.swift](../src/clients/apple/shared/screens/join_workspace/JoinWorkspace.swift),
  keep the native iPhone input at full width. Show its dimmed value and spinner in the
  same overlay that masks the key between edits. Use `.transition(.identity)` so they appear and
  disappear immediately. Keep the keyboard, sheet, spinner and toast motion.
- Disable the invite or secret key while checking it. Test that each field becomes
  editable again after a failed reply on iPhone and Mac.
- Use a native secure text field in [JoinKeyInput.swift](../src/clients/apple/ios/JoinKeyInput.swift).
  Restore the masked key on focus so Delete removes one character. Replace a complete
  key on paste. Count an explicit repeat of the same key as a new lookup.
- Start timing the five-second foreground check before `activate()`. If the call stalls,
  the [Join test](../tests/ui/screen_gallery/iphone/join_workspace/JoinWorkspaceTests.swift)
  now fails at the affected preview.
- Check toast appearance immediately. Measure position after the existing stable capture.
  A trace run exited 101 after comparing an entering toast at y 23 with a settled one at y 69.
- Capture the toast before querying whether the field unlocked. After one Delete, wait
  for exactly 21 characters. Never send a second Delete to make the check pass.

## Verification

- After the final test edits, Join passed three consecutive times on iPhone and
  three on Mac. Ran each platform alone, then both together twice in fresh VMs.
  All 66 captures passed the original comparison. All 33 iPhone captures matched
  byte for byte. No other scenarios ran.
- On the final build two simulators each repeated 33 lookups, alternating typed
  invites and keys. They pressed Home every third time and in both normal previews.
  All 26 returns took under 98 ms. Both simulators also handled six extra lost key
  replies each. All 864 animation requests got replies. The 22 images matched the
  approved files byte for byte.
- In 20 traced lookups the keyboard still moved. No field or spinner animation
  stopped early. With 2.2 s replies, each platform passed all 11 comparisons.
  Both disabled the field and action and recovered after a lost reply. Switching
  methods ignored the late reply. The iPhone field stayed 305 points wide.
  The Mac action stayed at y 459.
- Verified the MacBook app, desktop service and Agent Manual app. The installed
  simulator executable matched the tested file. All five lint checks passed.
- With the final app, round one passed all 64 comparisons. The suite exited 1 in
  round two. XCTest read 22 characters just after Delete. The failure recording
  shows the change from 22 to 21. On Mac, querying the field took 3.53 s before
  the unavailable toast capture missed its stability deadline. Welcome and workspace
  role checks also failed. Left their code and all time limits in place. The gallery
  check reported stale captures after the test edits. Focused runs do not republish it.
- Repeated Delete in a single iPhone Join test after 16 lost replies. Eight typed
  deletes and eight on-screen Delete taps each left 21 characters. All 11 comparisons
  passed.
- In Agent Manual both fields locked during an 800 ms reply and kept their values
  on failure. Delete left 21 dots. Correcting the last character opened Studio.
  Restored the original service and workspace selection.
- Initially, the first edit erased all 22 characters even with `clearsOnInsertion`
  off. Paste appended another 22. Pasting the same key after losing a reply skipped
  the lookup. Both paste tests exited 101. With the native field, Select All and
  Delete cleared the key. Typing added one character. Paste replaced the whole key
  from the simulator's local clipboard, including on a retry with the same value.
- The original build passed 26 typed invites but stalled in a two-simulator test
  after the 28th extra lookup, a key. The keyboard had closed 220 ms before the drag.
  Both main-loop replies arrived. The last two of 283 animation requests went
  unanswered. The drag took 120.95 s (exit 101). The other phone answered all 984.
- Removing the original fades passed 198 extra lookups, 96 lost replies, 70 Home
  returns and four full runs. All 3,050 animation requests got replies.
- Tracing the inline spinner found 12 interrupted fades in 20 lookups even with
  `.animation(nil)`. Resizing or clipping the field also interrupted animations.
  A fixed gradient clipped the caret and changed two screenshots (exit 101).
- Two earlier stress runs stopped for other reasons. After 169 lookups and 57 returns
  the host exceeded its 350 ms limit (exit 75). After 61 lookups both simulators went
  Home together. One missed suspension. The other activated in 73 ms but a button query
  took over five seconds (exit 101). All 626 animation replies arrived within 900 ms.
- An earlier Mac recording missed the toast capture deadline (exit 101). Another
  run differed only in the [Welcome icon](2026-12-16-02-18-tahoe-gallery.md#failures-and-controls)
  on four images (exit 1). Both passed on repeat with the original limits and references.

## Follow-ups

- Requested Noah's review of the disabled field and inline spinner on iPhone and Mac.
