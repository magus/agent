# iPhone workspace swipe

## Context

After dragging Add workspace down by its grabber, an upward swipe on Quiet Lake sometimes
closes the picker and selects it. Keep Amber Grove selected and the picker open. Check the
gesture outside XCTest too. See the [prior failures](2026-12-18-01-26-iphone-picker-swipe.md).

## Decisions

- Keep the short list, the grabber dismissal and the selection checks in the regression test.
- Noah approved dismissing Add with a downward drag and keeping Amber Grove selected
  after swiping up on Quiet Lake. A tap should still switch workspaces.
- Keep the native tap recognizer. Measure travel in the window so scrolling the row cannot
  change the distance. Use [SwiftUI's default drag distance][drag] of 10 points.

## Changes

- Check movement and lift in
  [Workspaces.swift](../src/clients/apple/shared/screens/workspaces/Workspaces.swift).
  Keep the existing accessibility action and Mac button.
- Check a second swipe at 4,000 pixels per second before tapping Quiet Lake in the
  iPhone test. This can reach the lift before UIKit sends a move.

## Verification

- The original focused run failed at WorkspacesTests.swift:54. In a separate trace,
  10 of 16 swipes switched workspaces. Each moved 17 points before ending 40 points
  from the start after about 33 ms. UIKit reported a tap on those ten releases.
- Two direct 40-point drags in Device Hub also selected Quiet Lake in Agent Manual.
  One followed the grabber's dismiss action. The other skipped Add. Device Hub sent a
  single move in under 1 ms, too fast to pull Add down. XCTest used the full pull.
  No physical finger test.
- The fix passed 17 swipes with grabber dismissal. In a separate XCTest trial, 14 of
  24 drags from 12 to 40 points switched on the original build. With the change all
  24 and a two-finger tap kept Amber selected.
- On the original build, `.fast` switched twice in six tries after dragging down Add.
  At 4,000 pixels per second the same action switched six times out of six.
- A temporary 22-row list scrolled more than 50 points after a held drag. The current
  selection stayed put. The last workspace became tappable and opened on tap.
- Across both builds of the fix, 17 direct drags kept Amber selected. A tap with
  4.5 points of movement, a normal tap and the accessibility action all switched.
  Restored the original Agent Manual selection and stopped the local fixture.
- The full iPhone run passed all 31 captures. Additional checks in that run confirmed
  that dragging down by the picker's grabber or from an unselected row still dismissed
  the picker and kept the current workspace.
- Lint passed. The installer verified the MacBook app, its desktop service and the
  Agent Manual app.
- Four consecutive runs passed both swipe speeds and a tap. All 16 iPhone Workspaces
  screenshots matched their reference files byte for byte. The picker test passed
  twice more on the final app, including the [run that failed on other screens](2026-12-19-00-43-iphone-join-resume.md#verification).

[drag]: https://developer.apple.com/documentation/swiftui/draggesture/init(minimumdistance:coordinatespace:)
