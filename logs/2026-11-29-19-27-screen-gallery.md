# screen-gallery

## Context

Review Mac and iPhone UI changes against screenshots of the regular app. Start with Linked devices.
Run the gallery through Cargo, reuse the signed builds, and use an isolated service and simulator.

## Decisions

- Keep scenarios and references in `tests/screen_gallery`. Write captures and the HTML review
  page under `target/screen-gallery`.
- Compare decoded pixels. Mac window captures can vary slightly because of the compositor.
  Check simulator popover shadows and the Mac sidebar against repeated captures. Verify the
  comparison with an actual label edit.
- Use an isolated simulator for each gallery run. Reuse it across screens in that run.

## Changes

- Added Mac accessibility and simulator XCTest captures with a shared image comparator.
- Added workspace invite, access, account, chat, device, JSON, and settings scenarios. The gallery
  index uses `gallery.template.html` to list captures from the current Cargo invocation.
- Group captures by flow. Label each platform above its horizontal row, stack alternatives at the same
  step, and caption each capture. Show admin review separately from the requesting device’s flow.
- Compare each capture with its reviewed reference and fail on a missing or changed reference.
  Reviewers accept a change by copying that capture. This avoids recapturing during acceptance.
- Check for missing simulator captures against the reviewed files. Write each Mac capture into
  the launch's temporary home before it can replace the previous run's capture.
- Keep the test device’s loopback socket bound from allocation through startup. A parallel suite
  run exposed an address-in-use race between the old probe and the real listener.
- Restore the initial conversation selection before each simulator launch. Wait for the saved
  reply to appear. Opus 5.5 Medium pointed out that every conversation has a Send button.

- Put captions below larger previews. Mark changed captures with an amber outline and a Compare
  changes button that opens the reference, current capture, and pixel difference.

- Organize flows under four product areas. Link directly to changed captures in reading order.

## Verification

- Verified in Chrome that all 61 preview links fit their images and that the space beside the
  Mac rename screenshot does not open it.

- Reviewed 31 Mac and 30 iPhone captures across 10 screens. The index contained all 61 image
  links. Both observed line counts on the Mac's generated-secret screen have reviewed references.
- Changed “Access” to “Workspace access” temporarily. The Mac diff highlighted 10,895 pixels
  across the three affected device rows. The test passed after restoring the label.
- A missing reference failed the comparator. Unchanged Linked devices runs passed on both
  platforms. The timed run took 62.13 seconds, including simulator startup.
- An immediate invite response can leave Request access below the visible area on iPhone. Saved
  the compact screenshot in `.scratch` and added the issue to TODO. The controlled service delay
  produces a full-height form.
- All 136 Cargo tests passed in 182.57 seconds. A second unchanged run of the standalone gallery
  matched all 61 captures in 174.24 seconds.
- Verified that the flow layout contains all 61 captures once across 13 scenarios. All 30
  iPhone captures matched. Four Mac captures differed. Saved chat and tool result each differed
  by one pixel. Sign-out confirmation lost its focus ring. The revoke capture missed its dialog.
