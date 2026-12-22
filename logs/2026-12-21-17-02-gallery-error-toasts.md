# Remove repeated error toast captures

## Context

The gallery showed the same screens again when an action failed and a toast appeared.
Keep the failure checks and reserve reference images for distinct layouts.

## Decisions

- Keep the empty Devices list, inline key mismatch and success captures. The Toast tests
  cover the shared appearance and message widths on both platforms.
- Capture a screen in the test that already visits it. If needed, prepare its starting
  data in the service or render an isolated component directly.

## Changes

- Removed 15 toast states per platform from the tests, registry and references. Welcome and
  Secret key each lost one, Join lost four, workspace Settings lost two and Devices lost seven.
- Kept the failure and recovery checks. On iPhone, wait for a steady toast frame before
  checking its position. The previous screenshot provided that delay.
- Of the remaining 73 images, 69 come from running app tests. The other four render Toast
  styles and sample widths directly with SwiftUI. Documented the rule in the gallery README.

## Verification

- In the 103-image run, saving and comparing the 15 removed states took 11.94 s on Mac
  and 11.45 s on iPhone. The platforms overlap.
- The 14 gallery unit tests and five lint tests passed. The local service test needed access
  to the loopback socket outside the sandbox.
- The first gallery attempt stopped at our version check before XCTest ran. Xcode on the Mac
  had changed to 27.3 (27C47) while the VM still ran 27.2 (27B52). Used a copy of the VM's Xcode for
  `tests/run.sh gallery` with `DEVELOPER_DIR` set only for that command. Removed the temporary
  Xcode, archive and VM clone after verification.
- All 14 Mac and 12 iPhone methods passed. The 37 Mac and 36 iPhone images matched. Verified
  that the published gallery contains exactly the retained images and no retired variants.
  All three viewer tests, `gallery.py check` and `git diff --check` passed.
- The Mac group fell from 203 to 187 s and iPhone from 166 to 154 s. Devices alone went from
  73.8 to 66.2 s on Mac and 110.0 to 97.9 s on iPhone. These are single runs.
- Including setup and publication, gallery time rose from 224 to 249 s. Switching toolchains
  rebuilt the runner (15 s) and apps. The VM and builds were ready in 41 s, up from 16 s.
  The new run excluded unrelated tests and review app installs.
