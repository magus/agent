# Stabilize Apple UI tests and fix missed taps on iPhone

## Context

Noah asked why testing can take an hour, whether to disable animations, and whether
the full suite passes consistently on master while the MacBook is in use.
After the UI review, Noah asked to commit the toast fix, Welcome renderer selection
and Devices test changes separately.

## Decisions

- Keep the local VM, 350 ms desktop guard, normal motion and original image limits.
  Turning off motion hid a real tap bug and saved little time in the Mac Join trial.
- Use `tests/run.sh non-ui` or one UI scenario while editing. Run `tests/run.sh`
  before landing and reserve `tests/run.sh 4` for repeatability. This investigation
  took over two hours. I restarted full batches after failures. The 17 completed
  rounds alone took 69m 24s across seven batches. The remaining time went to an
  interrupted round, focused trials, diagnosis and fixes.
- Of 99 saved MacBook rounds from Dec 13–22, all local groups passed. Both UI
  groups passed in 68. Another 24 ended on images, six had UI failures and one had
  a build failure. Counted rounds with local and VM logs, excluding mini trials.
  These include experiments and changed screens awaiting review. Seven batches
  passed four in a row. Four passed at least once before failing in the same batch.
- All 17 saved Dec 13 rounds passed. By Dec 22 the suite grew from 11 to 26 UI tests
  and 38 to 73 images. Median VM time on passing rounds rose from 78 to 215 seconds.
  In two later runs, Mac Devices took 81 and 86 seconds. Comparing all 37 Mac images
  took about two seconds per run.

## Changes

- In `ToastWindow.swift`, clear the iPhone tap area when dismissal starts. In
  `ToastHost.swift`, only the current message can set it. Text, layout and the
  400 ms transition stay the same. The Devices service fixture returns a conflict
  120 ms into dismissal. Check the replacement still accepts a tap after that exit.
- In Join and Devices, wait for each message to accept input. Check it disappears
  within one second of a single click or tap, before its timer normally expires.
- In `DevicesTests.swift`, wait for the editor switch before capturing. Use Select
  All for names. A triple tap left “Mac Office Mac” in the field. Press the open
  side of the iPhone switch for 300 ms. Check the values and the exact confirmation
  title. Updated `docs/tests/mac-test-runners.md` with the switch trial results.
- Require six seconds of unchanged frames for just the iPhone `verify` and
  `key_mismatch` images. That covers the usual five-second device list refresh.
- Let Welcome and Join request Metal explicitly in Simulator. Use the existing
  15-second test deadline for the live greeting. Keep the static icon check.
  Normal launches still have the two-second fallback.

## Verification

- Three full passes preceded a desktop guard stop. The next run removed the stopped
  clone. Mac Join later clicked through a moving error and closed the sheet behind it.
  With motion, 18 of 24 immediate checks found a visible message that was not ready.
  Without motion, none did. Waiting for input worked in both modes. In a separate
  24-click trial per mode, Join took 43.65 and 43.56 seconds. The one-second check
  caught two intentionally skipped clicks that a two-second check missed.
- Suppressing app and UIKit animations outside Welcome changed three iPhone images
  by 19, four and four pixels. Four pixels also changed once with only Mac motion off.
  With normal motion the stress test matched all 73 images and each platform passed
  26 name replacements. Removed the temporary probes.
- The outgoing iPhone message cleared the new tap area about 275 ms after it was set.
  A 700 ms pause reproduced the missed tap. The fix passed on Simulator with an
  identical image before the tap. No physical phone was tested.
- Separate rounds passed every interaction but caught an editor still showing the
  pressed pencil, two Join images with the static icon, then a missed 150 ms press.
  The first Join image matched the approved static version exactly. The last failure
  left Tool on. All three confirmations had the same button.
- A drag navigated back. Quick taps on the switch worked 32 times in one row, then
  missed after changing rows. With 300 ms presses, all 24 changes across 16 row
  openings passed, as did all four Devices tests and 12 images.
- After removing the extra loop, two rounds passed in 237 and 251 seconds.
  In round three all 156 tests passed. Four pixels on the disabled verification
  button differed by four color levels, one above the existing limit. The image
  passed a two-second stability check. The desktop guard peaked at 11.6 ms.
- In 32 presentations the edge started darker ten times. Every final sample after
  five seconds matched. One took 3.07 seconds to match. In the second trial the
  four key mismatch redraws came 279–388 ms after the next list request. The longest
  interval between requests was 5.34 seconds. No pixel values enter the test logic.
- Final `tests/run.sh 4` passed in 17m 01s including both installs. Rounds took
  233, 249, 250 and 281 seconds. Each passed the same 130 local, 14 Mac and 12 iPhone
  tests and 73 image checks without retries. All 52 switch presses and 36 message
  dismissals ran. The iPhone group finished before the Mac group every time.
  The peak desktop query took 18.3 ms. The gallery freshness check passed.
- Verified the running MacBook app, desktop helper and Agent Manual. The executables
  matched the VM inputs. No test clone or lock remained. The two normal simulators
  and VM templates remained. Left the mini workspace service unchanged.
- The suite skips `deploy_test::install_and_restore`. Kept this check to the normal
  suite after Noah flagged the elapsed time. No packaging code changed.
- Lint, VM host tests and ShellCheck at warning level passed. Default ShellCheck
  reports the existing SC2030 and SC2031 notes on the subshell timer in `tests/run.sh`.
  The host uses Xcode 27.3 and the VM uses 27.2.
