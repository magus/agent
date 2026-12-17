# Tests

## Full suite

Run from the repository root in your usual macOS login. On a new Mac,
[prepare the test VM](#prepare-the-test-vm) first. The **host** is the Mac where you
start the tests. Each UI command runs in a fresh copy of the **virtual machine (VM)**,
which has its own Mac desktop and two iPhone simulators.

```sh
tests/run.sh
```

Use one run for everyday checks. Run `tests/run.sh 4` when reviewing a new or changed gallery
state, or when a change could affect timing or test isolation. For an intentional visual change,
review the diff first, then run the four checks against the approved reference. The runner stops
at the first failure.

After all runs pass, the installer checks build inputs again, reuses current signed builds,
and installs Agent in `dist/Agent.app` and on **Agent Manual**. It checks both signatures and
running executables. The suite also compares the SHA-256 of the MacBook executable with the
copy in each VM. A failed install or verification fails the command. Updates preserve workspace
data.

## Screen captures

[tests/ui/screen_gallery](../../tests/ui/screen_gallery/README.md)

## Non-UI suite

Run `tests/run.sh non-ui` for the Rust workspace and its integration tests while using the
MacBook. This runs the same non-UI group as the full suite. It skips both
platform galleries and leaves the VM, simulator and review apps alone.

## Focused tests

**Rust library test**

```sh
cargo test --lib -- --list
```

Replace `TEST_NAME` with the full name of a non-UI test from the list.

```sh
cargo test --lib TEST_NAME -- --exact
```

**Mac and iPhone UI tests**

Run one platform or append a scenario name. These commands keep the combined gallery
and review apps intact. Use **Agent Manual** for [manual testing](../development/README.md#simulator).

```sh
tests/run.sh mac join_workspace
tests/run.sh iphone secret_key
```

## Lint

```sh
tests/lint/run.sh
```

## Prepare the test VM

All UI tests share one snapshot, `agent-gallery-ready`. Each run resumes a disposable
copy. Only `tests/run.sh prepare` needs the stopped Xcode template, `agent-mac-xctest`.

Use an Apple silicon Mac running macOS Tahoe or later for host-only networking. Keep the Tahoe
base image in Tart's default store, `~/.tart`. Clone it for Agent so other projects can reuse it.
On a fresh installation, run:

```sh
brew install openai/tools/tart
tart clone ghcr.io/cirruslabs/macos-tahoe-base:latest macos-tahoe-base
tart clone macos-tahoe-base agent-mac-xctest
tart set agent-mac-xctest --cpu 2 --memory 6144 --display 1440x900pt
```

Run `tart run agent-mac-xctest` once to prepare the template. In the VM, choose
Appearance → Dark and install full Xcode in Applications. Select it with
`sudo xcode-select -s /Applications/Xcode.app/Contents/Developer`. Open Xcode, review the
license and finish first launch. Verify with `xcodebuild -checkFirstLaunchStatus`.
The gallery uses Accessibility to position the window. Keep the template free of test data.
Shut it down before running tests. Use the same Xcode build on the host and VM.

The VM needs passwordless sudo for `/bin/date` to reset its clock after resume.
Install the iOS runtime specified in `tests/apple/iphone/device.json` on the host.
Prepare the shared image once.

```sh
tests/run.sh prepare
```

Only `prepare` runs the two setup scripts in `tests/ui/vm/`. On the MacBook,
`host_vm_prepare.sh` copies the verified iOS simulator disk image, device settings and
`vm_prepare.sh` into a temporary folder. The VM reads that folder through a read-only mount.
Inside the clone, `vm_prepare.sh` imports the disk image into the VM's simulator library.
It waits for the iOS shared library cache before booting **Agent Test Template**.
It then boots the number of copies set by `simulator_count`
in `tests/apple/iphone/device.json` (currently two) and lists the available XCTest cases.
It removes the iPhone test runners before suspension. Increasing the count requires
a new snapshot.
The resulting `agent-gallery-ready` snapshot contains no Agent installation or test
results. The original VM and the host simulators stay untouched. Ordinary UI runs
resume a disposable copy of the snapshot and run `vm.sh`. Each run supplies the current
app and tests separately. Editing either does not require another `prepare`.

Allow several minutes for setup. The VM uses eight CPU cores and 16 GiB of memory while
running. A suspended image uses disk space and runs no workers. Preparation requires a
stopped template and refuses to overwrite an existing snapshot. To refresh after an
Xcode, runtime or template change, stop tests and keep a fallback with
`tart rename agent-gallery-ready agent-gallery-previous`. Run `tests/run.sh prepare`
and then `tests/run.sh 4` to verify the replacement before removing the previous image.

## Test runner

| Command                | What runs                            | Output                                          |
| ---------------------- | ------------------------------------ | ----------------------------------------------- |
| `tests/run.sh`         | Both UI platforms and non-UI tests   | Publish the gallery and verify review apps      |
| `tests/run.sh mac`     | Mac only                             | Keep `run-1/mac` in the dated run folder        |
| `tests/run.sh iphone`  | iPhone only                          | Keep `run-1/iphone` in the dated run folder     |
| `tests/run.sh gallery` | Both UI platforms                    | Publish the gallery and leave review apps alone |
| `tests/run.sh non-ui`  | Rust tests outside the two UI groups | Print results in the terminal                   |

Append a scenario to either single-platform command to run it alone. For example,
`tests/run.sh iphone join_workspace` uses one simulator. See the
[gallery guide](../../tests/ui/screen_gallery/README.md) for the scenario names.

Single-platform runs leave the combined gallery intact. The runner prints the dated run folder.

While the VM resumes, `tests/ui/vm/host_build_tests.sh` builds the requested apps and
XCTest targets on the host. Each target uses two build jobs. The VM checks the
Xcode version and copies the products from the read-only input folder. Only the
capture folder is writable from the VM.

The platforms run the same Rust scenario list. Each scenario has a separate service
directory. When both platforms run, `vm.sh` starts the Mac tests first. It waits for
`prepare_window` to position the first Mac window before starting the iPhone tests.
This keeps simulator installation from delaying the first frame of Welcome.
The platforms then run in parallel.

- On Mac, the VM uses its own desktop and clipboard, a 2× display and Display P3.
  The host copies the signed MacBook app from `dist/Agent.app` under the build lock.
  Rust launches that copy with a temporary home and limits connections to localhost.
  XCTest attaches to it. The [Mac tests](../../tests/ui/screen_gallery/README.md#how-the-suite-publishes-the-gallery)
  capture the window without needing Screen Recording permission.
- On iPhone, the VM verifies each simulator's identity, model, runtime, boot state
  and absence of Agent and its test runner before installation. The
  [iPhone runner](../../tests/ui/screen_gallery/runners/iphone.rs) uses measured durations
  to balance the work. Installation on the next phone waits until the previous phone
  starts its first capture. Each phone has its own app data and clipboard.
  A focused run uses one phone.

Both startup waits end if the preceding test group exits or after 15 seconds.
The other tests can still run if a launch fails.

The host deletes the disposable VM and both simulators together. The suite lock
protects the Tart name `agent-mac-test-run`. The host records the clone's MAC address
in `.build/tests/`. Before cloning again it stops and deletes a leftover VM only if
the address matches. If the record is absent or differs, inspect the VM before
removing it. This includes a crash between cloning and recording the address.

XCTest writes iPhone results to `run-<number>/diagnostics/iphone/*.xcresult`. These bundles
survive publication. Mac result bundles stay on the disposable VM and disappear on deletion.

The non-UI group runs at background priority during a full run so the MacBook can schedule
desktop work first. A standalone `tests/run.sh non-ui` keeps its usual priority.

`tests/core/monitor_host.py` measures WindowServer response time on the host. A missed 350 ms
deadline stops the suite's process group with status 75. The next UI command recovers any
remaining registered VM before it starts.

For a failure, inspect `mac.log`, `local.log`, `iphone.log` or the shared VM's `vm.log` under
`.scratch/YYYY-MM-DD-HH-mm-tests/run-<number>/`. The runner prints the path.

The runner uses `tart stop` before deleting a clone. Killing Tart directly can leave
idle networks behind.
If Tart reports `Failed to create a vmnet network for host-only networking: general failure`,
pause VM launches for at least 65 seconds, then rerun the command. In
[two benchmark series](../../logs/2026-12-13-20-56-tart-network-startup.md), macOS
retired the network service about a minute after the last failed request.

## Suite timings

Use `tests/run.sh` to measure normal development runs. Time from launch through process exit.
Include builds, device setup, tests, cleanup, gallery publication and review app checks.
The groups overlap. The VM time includes startup, both UI groups and shutdown.
Keep warm runs separate from rebuilds and one-time image preparation.

Use `tests/run.sh mac` or `tests/run.sh iphone` to measure one platform in isolation.
The guard prints the slowest completed window list request. A request that times out can
cancel a run even if all completed requests were fast.

Open `run-1/mac.log` and `run-1/iphone.log` in the printed folder. Each `Scenario` line
includes service setup, all XCTest calls and service checks for that scenario. The runner
logs elapsed time even on failure. Use successful runs to review the iPhone estimates.

Each `xcodebuild` duration includes the XCTest case. Compare it with the corresponding
`Test Case` line to estimate how much time the command spent outside the case.
Both builds overlap VM startup.
Mac launch includes window positioning and overlaps Xcode startup. On iPhone, XCTest
launches the app inside the case. Capture times include the stability and banner checks.
Times from concurrent simulators overlap. Use the group elapsed time for the total.
