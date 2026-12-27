# Tests

## Full suite

Run from the repository root in your usual macOS login. On a new Mac,
[prepare the test VM](#prepare-the-test-vm) first. The **host** is the Mac where you
start the tests. Each UI command runs in a fresh copy of the **virtual machine (VM)**,
which has its own Mac desktop and two iPhone simulators.

```sh
tests/run.sh
```

For everyday changes, run the [smallest relevant check](#focused-tests) once. Use the full
suite when the change spans several parts of the app.

After all runs pass, the installer checks build inputs again and reuses current signed builds.
It launches `.build/native/macos/development/Agent.app` on the MacBook and installs Agent on
**Agent Manual**. It checks both signatures and running executables. The suite compares the
SHA-256 of the MacBook executable with the copy in each passing VM. A failed install or verification
fails the command. Updates preserve workspace data.

## Repeatability

Use `tests/run.sh 4` to check timing or test isolation. For an intentional visual change,
review the diff and approve the reference before checking repeatability.

The target is four passes on the same inputs. If Tart exits before the VM is ready or the
input mount times out, the runner retries up to twice. This requires passing local tests
and no sign that either UI platform started. A successful round resets the retry count.
Three startup errors in a row stop the command so you can check the VM.

An assertion, missing screenshot, image difference or other failure stops the command
immediately. Inspect the logs. Image differences appear in the
[current gallery](../../.scratch/gallery/index.html). Other failures with captures keep a gallery
in `run-<number>/gallery/index.html`. Fix the cause when possible. If the evidence points to a
flake, use the printed `tests/run.sh resume <batch>` command to collect the remaining passes.
For example, after two passes and a failed assertion, you still need two passes. Investigate
each new failure before resuming again.

The dated `.scratch/` folder printed after `Suite logs` holds the batch. Each `run-N` folder
records one attempt. A `pass-N` file marks a successful attempt. On resume the runner checks
the fingerprint in `repeat.id` before reusing those passes. Changes to the app, tests or
references require a new batch. A fresh `tests/run.sh 4` always starts at zero.

Keep the actual counts when reporting reliability. For example, four passes in five attempts
meet the repeatability target and still include one failed attempt. A successful focused run
or gallery refresh does not count as a full round.

## Screen captures

[tests/ui/screen_gallery](../../tests/ui/screen_gallery/README.md)

## Non-UI suite

Run `tests/run.sh non-ui` for the Rust workspace and its integration tests while using the
MacBook. This runs the same non-UI group as the full suite. It skips both
platform galleries and leaves the VM, simulator and review apps alone.

## Focused tests

**Suite runner and gallery publication**

Run `python3 tests/run/run.py` after changing the retry or publication rules. It simulates
failed rounds in temporary repositories. It leaves the VM and review apps alone.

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

### Remote app updates

Run `cargo test -p deploy` for the host checks. Run `tests/run.sh mac-update` for the
[rollback tests](../../packaging/macos/deploy_test.rs) in a disposable Mac VM. The VM
runs the receiving command locally, so it needs no Tailscale account.

## Lint

```sh
tests/lint/run.sh
```

## Prepare the test VM

All UI tests resume a disposable copy of `agent-gallery-ready`. If you already have
a working snapshot, keep using it. To create one, start with a stopped
`macos-tahoe-base` in Tart's default store, `~/.tart`. Preparation works on a clone
so other projects can share the base.

Use an Apple silicon Mac running macOS Tahoe or later for host-only networking.
If you already have the local base, skip the clone.

```sh
brew install openai/tools/tart
tart clone ghcr.io/cirruslabs/macos-tahoe-base:latest macos-tahoe-base
```

On the host, select full Xcode with `xcode-select`, review its license and finish
first launch. Install the iOS runtime specified in `tests/apple/iphone/device.json`.
Preparation checks the host license first. Inside the clone it accepts the same
license with `xcodebuild -license accept` and installs components with
`xcodebuild -runFirstLaunch`.

```sh
tests/run.sh prepare
```

Allow [six to seven minutes](../../logs/2026-12-16-02-18-tahoe-gallery.md) for preparation.
The clone uses eight CPU cores, 16 GiB of memory, a disk of at least 86 GB and
a 1440×900 pt display. The base supplies a logged-in desktop and passwordless
sudo inside the VM for installation and clock synchronization.

1. `host_vm_prepare.sh` archives the selected Xcode without its App Store receipt.
   The VM reads that archive and the verified iOS runtime through a read-only mount.
2. `vm_prepare.sh` installs Xcode and sets Dark appearance and a steady text cursor.
   The host restarts the clone to apply the settings.
   The VM verifies that the Xcode builds match and imports the runtime.
3. The VM waits for the iOS shared library cache before it boots **Agent Test Template**.
   It then boots the number of copies set by `simulator_count` in
   `tests/apple/iphone/device.json` (currently two).
4. The VM checks the display, lists XCTest cases without running them and removes
   the iPhone test runners.
5. The host suspends the clone as `agent-gallery-ready` and removes the temporary
   inputs. The suspended image uses disk space and runs no workers.

The snapshot contains no Agent installation or test results. Each UI run supplies the
current app and tests. Editing either does not require another `prepare`.

After a host Xcode update, keep using the existing snapshot. Normal runs warn when the
Xcode builds differ and still run the tests. Refresh the snapshot if the VM can no longer
run the host's test bundles, if you change the runtime or base, or if you increase the
simulator count.

If the host reports an outdated CoreSimulator, check `xcodebuild -checkFirstLaunchStatus`
on the Mac. Open Xcode there to finish installing any pending support packages. The VM
uses its own copy of CoreSimulator.

Preparation refuses to overwrite an existing snapshot.
To keep a fallback during a refresh, stop tests and rename the old snapshot with
`tart rename agent-gallery-ready agent-gallery-previous`. Run `tests/run.sh prepare`
and then `tests/run.sh 4` to verify the new image before removing the previous one.

## Test runner

| Command                | What runs                            | Output                                          |
| ---------------------- | ------------------------------------ | ----------------------------------------------- |
| `tests/run.sh`         | Both UI platforms and non-UI tests   | Publish the gallery and verify review apps      |
| `tests/run.sh 4`       | Four successful full rounds          | Count all attempts and retain passing rounds   |
| `tests/run.sh resume <batch>` | Remaining rounds after investigation | Reuse passing rounds and keep failed logs |
| `tests/run.sh mac`     | Mac only                             | Keep `run-1/mac` in the dated run folder        |
| `tests/run.sh iphone`  | iPhone only                          | Keep `run-1/iphone` in the dated run folder     |
| `tests/run.sh gallery` | Both UI platforms                    | Publish the gallery and leave review apps alone |
| `tests/run.sh non-ui`  | Rust tests outside the two UI groups | Print results in the terminal                   |

Append a scenario to either single-platform command to run it alone. For example,
`tests/run.sh iphone join_workspace` uses one simulator. See the
[gallery guide](../../tests/ui/screen_gallery/README.md) for the scenario names.

Single-platform runs leave the combined gallery intact. The runner prints the dated run folder.

While the VM resumes, `tests/ui/vm/host_build_tests.sh` builds the requested apps and
XCTest targets on the host. Each target uses two build jobs. The VM copies the products
from the read-only input folder. Only the capture folder is writable from the VM.

The platforms run the same Rust scenario list. Each scenario has a separate service
directory. When both platforms run, `vm.sh` starts the Mac tests first. It waits for
`prepare_window` to position the first Mac window before starting the iPhone tests.
This keeps simulator installation from delaying the first frame of Welcome.
The platforms then run in parallel.

- On Mac, the VM uses its own desktop and clipboard, a 2× display and Display P3.
  The host holds the build lock while it copies `.build/native/macos/development/Agent.app`.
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
`.scratch/YYYY-MM-DD-HH-mm-tests/run-<number>/`. The runner prints the path. If the VM
stopped before either platform wrote a report, only logs are available.

The runner uses `tart stop` before deleting a clone. Killing Tart directly can leave
[idle networks](../../logs/2026-12-16-02-18-tahoe-gallery.md#host-only-networking) behind.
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
