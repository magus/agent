# Keep Agent’s UI tests in the local VM

## Context

Noah wanted faster feedback during other work on the MacBook. He asked to compare past
failures, remote Macs and the existing mini, then try the mini under its current account.
He also wanted a disk usage check. The mini runs the live workspace service.

## Decisions

- Use the local VM. The mini reduced MacBook load, but Noah found its 11-minute rounds
  too slow to justify maintaining a second runner.
- Keep the iPhone test fixes. A button edge and a missed switch action failed on both
  machines. Moving the tests alone could not resolve them.
- Noah asked to remove the trial image and private Tart installation from the mini
  after choosing the local runner. Keep the live service and other files intact.
- Restore the original Cargo output location. The trial's override was unrelated to the
  UI failures. Compare both switch gestures on the same app build to check the fix.
- Keep the three test fixes together and commit the research and work log separately
  so reviewers can assess the code on its own.

## Changes

- Recorded the [timings, failure evidence, disk usage and costs](../docs/tests/mac-test-runners.md).
- Deleted the stopped `agent-mini-ready` VM, its private Tart 2.43.0 app, the idle
  test lock and the empty Tart directories the trial created on the mini.
- Removed the trial SSH transport, mini worker, VM settings and extra commands.
  Restored the standard VM startup, two simulators, desktop guard and parallel UI groups.
  Removed the leftover `CARGO_TARGET_DIR` override from `tests/run.sh`.
- Wait for two seconds of unchanged frames on both Devices verification images.
  Use a 150 ms press for iPhone switches. Check that Admin turns on before saving.
  In Settings, close the iOS typing tutorial if present and wait for the name to clear.
  Kept the approved images, comparison limits and app code unchanged.

## Verification

- Both UI groups passed in 12 of 19 recent rounds. All 12 non-UI groups passed.
  Four desktop cancellations in 221 earlier commands occurred among the seven busiest.
- The mini’s existing login had a locked 1× display and Agent open. Two 8 GiB VM
  trials triggered host memory pressure. Concurrent UI groups at 7 GiB missed two
  assertions. The trial then ran one platform at a time in separate 7 GiB VMs.
- Earlier batches failed on four pixels and iPhone interactions. The longer replay
  showed the wrong pixels in five of 18 first frames and none of 108 later frames.
  The typing tutorial appeared again and the test dismissed it.
- On the same app build, 50 ms taps missed twice in 12 attempts on the mini and
  three times in 24 attempts on the MacBook. All 36 presses at 150 ms worked.
  Each trial started with Admin off and waited for the switch to accept input.
  Every miss still read off 450 ms later. The local run then passed all four Devices
  cases and 12 image comparisons. Removed the loop and rebuilt the regular test bundle.
- The final mini trial passed four rounds in 45 min 13 s. Each matched the 205 s
  MacBook run's executable hashes, 130 non-UI passes, 26 UI cases and 73 image paths.
  All 540 read-only service checks succeeded. No service restart or account change.
- Free space on the mini rose from 34.3 to 83.4 GiB. Verified the trial paths were
  gone. The workspace service answered before and after cleanup with the same PID.
  Workspace service data used 17 MiB. November Agent builds used 2.39 GiB.
  The account could not attribute 52 GiB on the Data volume. Left pre-existing files intact.
- After removing the prototype, `tests/run.sh` passed in 221 s. Both app builds and all
  26 UI case names and 73 image paths matched the earlier local run. All 130 non-UI
  tests passed. The separate Mac update test stayed skipped. The gallery was current.
  The installer verified the running apps on the MacBook and Agent Manual.
- After removing the Cargo override, the focused iPhone run and `tests/run.sh non-ui`
  used `target/`. All 130 non-UI tests passed. The VM scripts and `tests/run.sh` match
  the original files. Host tests, ShellCheck, lint and `git diff --check` passed.
  Verified the saved trial patch with `git apply --check`.
