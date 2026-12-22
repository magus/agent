# Run gallery tests across Xcode versions

## Context

An Xcode update on the Mac stopped the gallery before XCTest ran. Check whether the existing VM
can run the host's test bundles and distinguish that from pending Xcode setup on the Mac.
After confirming the VM still works, finish the Mac's Xcode update and verify Agent Manual.

## Decisions

- Warn about different Xcode builds and try the tests. Keep preparation strict because it
  installs the host's copy of Xcode in a new snapshot.

## Changes

- `tests/ui/vm/vm.sh` reports mismatched builds as `host_xcode` and `vm_xcode` with their
  exact values. It continues unless reading a version fails. `tests/run.sh` includes the
  warning in the combined summary.
- Updated the snapshot refresh instructions in `docs/tests/tests.md`.
- Ran `xcodebuild -runFirstLaunch` on the Mac to finish installing Xcode 27.3's support
  files. Restarted Agent Manual after the installer stopped the simulator.

## Verification

- After the December 21 App Store update to Xcode 27.3 (27C47), the setup check returned 69.
  Completing setup updated `XcodeSystemResources` from 27.2 to 27.3 and CoreSimulator
  from 1174.21 to 1215.3. The setup and license checks now pass.
- Agent Manual booted on iOS 26.5. Verified that the running app matched the existing
  signed executable and that the workspace screen loaded.
- Local checks covered matching versions, a minor update, a build-only update, a missing
  version file, a failed version query and rejection of a mismatched build during preparation.
  All passed, as did the existing VM host tests. Both scripts passed Bash syntax checks and
  ShellCheck reported no new findings.
- `tests/run.sh gallery` built with Xcode 27.3 on the Mac and ran with 27.2 (27B52) in the
  unchanged VM. The summary showed one warning. All 14 Mac and 12 iPhone tests passed.
  All 37 Mac and 36 iPhone images matched. The run took 232 s including setup.
- `gallery.py check` and `git diff --check` passed. The runner removed the disposable clone.
