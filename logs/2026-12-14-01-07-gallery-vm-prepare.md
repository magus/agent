# gallery-vm-prepare

## Context

Build `agent-gallery-ready` from `macos-tahoe-base` without maintaining
`agent-mac-xctest`. Measure setup and compare all 38 captures on the new image.

## Decisions

- Use an isolated `TART_HOME` containing an APFS copy of the stopped base. Keep the
  original snapshot and templates intact. Ordinary tests still use disposable clones.
- Keep the original snapshot and the `agent-mac-xctest` preparation path. The prototype
  built an image directly from Tahoe, but Mac captures were less reliable than the
  [previous seven full runs](2026-12-13-21-07-iphone-scheduling.md#verification).
- Use the host's selected Xcode and verified iOS runtime. The
  [earlier setup](2026-12-12-01-24-mac-xctest.md) used Xcode 27.2 with the user's
  license approval. Check the host license before accepting it in the clone.
- Keep all test steps, reference images and comparison thresholds unchanged.

## Changes

- Require a stopped Xcode template. Test that the host rejects a running or suspended
  template and an existing snapshot before cloning. Document how to keep a fallback
  in the [refresh guide](../docs/tests/tests.md#prepare-the-test-vm).
- Wait for the iOS shared library cache before booting the simulator template.
  Otherwise a simulator can keep loading separate libraries after the cache is ready.
- Set aside the direct Tahoe prototype and its Terminal workaround. Ordinary runs
  use the original desktop helper. The prototype archived Xcode without the App Store
  receipt, installed it in the clone, ran first launch and restarted after setting
  Dark appearance. It verified the active appearance and Xcode build before importing
  iOS. Tahoe restored Terminal at (40, 50) behind Agent at (36, 48), changing the
  same 19 pixels in every Mac capture. Hiding Terminal fixed that separate issue.

## Verification

- The prototype's `/usr/bin/time -p tests/run.sh prepare` took 378.60 s from the Tahoe base.
  Staging took 29 s, the two boots took 13 s each, Xcode installation took 106 s
  and the simulator phase took 210 s. Peak host window query was 42.6 ms.
  The template booted in 24 s instead of 62–64 s. Both phones mapped the same
  cache and the VM reported zero swap use just after boot.
- All 19 iPhone captures matched across four runs on the new image. Two full runs
  passed (77.61 s, 76.48 s). The first and fourth failed (89.37 s, 77.48 s).
  The five Mac captures from the Secret key launch differed at x 0, y 37–42.
  This [window edge difference](2026-12-13-01-10-xctest-profile.md#follow-ups)
  also occurred on earlier experimental images.
- Activating Agent and getting its main window before resizing passed once
  (78.25 s). `tests/run.sh 4` passed round one and stopped on round two with the
  same difference (153.75 s total). Reverted this experiment. Across all seven
  rounds, iPhone passed 7/7 and Mac passed 4/7. Removed the four isolated VM copies.
- The original snapshot passed all 38 comparisons in 79.20 s with a diagnostic
  probe and 88.23 s after removing the probes. Both verified MacBook and Agent Manual.
  The final gallery freshness check passed. The original disk identity and modification
  time were unchanged. No disposable VM or simulator remained.
  [Earlier preparation](2026-12-13-01-10-xctest-profile.md) took 229.73 s starting
  with Xcode already installed.
- After cleanup, shell syntax, ShellCheck, host tests, formatting, Clippy and lint
  tests passed. The cache step ran on the experimental rebuild. We did not rebuild
  the original image. In the prototype, simulated host license and first launch
  failures stopped before staging files.
- The cleaned-up tree passed `tests/run.sh` on the original snapshot in 82.03 s.
  All 38 comparisons, gallery freshness and both review app checks passed. The peak
  host window query was 4.9 ms. The review build emitted seven unrelated Rust warnings.

Earlier attempts with Xcode 27.2 (27B52), license EA2002 and iOS 26.5 (23F77) exposed
three differences in the saved state.

| Setup                             |     Time | Result                                                                        |
| --------------------------------- | -------: | ----------------------------------------------------------------------------- |
| First launch only                 | 126.85 s | License check failed. The runner removed the clone and archive.               |
| No restart                        | 546.48 s | Full run failed in 110.70 s. Mac stayed light and two Join captures differed. |
| Restart after installation        | 389.56 s | All iPhone images matched. Mac showed the Terminal corner (79.89 s).          |
| Hide Terminal at login            | 151.68 s | Accessibility could not hide the window that early.                           |
| Hide Terminal before Mac captures | 539.31 s | Mac matched. Join's unavailable sheet was higher (104.80 s full run).         |

- An appearance probe timed out (31.31 s). Restarting applied Dark appearance.
  AppKit could not hide Terminal. Accessibility in the VM fixed Welcome (20.84 s)
  and all 38 comparisons on the first restarted image (77.61 s).
- On the 539.31 s image, simulator 1 started at 09:45:47 UTC. The shared cache
  file appeared at 09:45:48. SpringBoard on phone 1 loaded UIKit separately.
  Phone 2 used the cache. VM swap use was about 6 GB. On the original snapshot
  both used the cache and swap use was 126 MB.
- XCTest took 4.62 s between tapping the invite field and typing on the slower
  image, 1.32 s on the original and 1.68 s and 1.30 s after preparing the cache first.
  These events cross the keyboard transition. The app measures the sheet height
  at runtime and replaces its contents when it receives the invite URL.
- Focused Join failed on both phones (76.71 s and 72.69 s). Restarting phone 1
  in a disposable clone brought swap use down to 312 MB. Both phones then used
  the cache. Join still differed on `invite_partial` and `unavailable` (92.18 s).
  That rules out a simple per-phone cache explanation. Removed the probes.

## Follow-ups

- To resume the experiment locally, run
  `git apply .scratch/2026-12-14-01-07-gallery-vm-prepare/direct-tahoe.patch`
  after checking it with `git apply --check`. This temporary patch reproduced all
  eight prototype files byte for byte on a scratch copy. Use an isolated Tart store
  for preparation. Keep the original VM intact.
- Before replacing the original snapshot, isolate the Mac edge difference. Compare
  the first window on the two images before and after positioning. Later launches
  in those same runs matched. The cause remains unknown.
