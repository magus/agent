# Tests

## Full suite

Run from the repository root in your usual macOS login. On a new Mac, follow
[Mac VM setup](#mac-vm-setup) first.

```sh
tests/run.sh
```

Use one run for everyday checks. Run `tests/run.sh 4` when reviewing a new or changed gallery
state, or when a change could affect timing or test isolation. For an intentional visual change,
review the diff first, then run the four checks against the approved reference. The runner stops
at the first failure.
After all runs pass, the installer checks build inputs again, reuses current signed builds,
and installs Agent in `dist/Agent.app` and on
**Agent Manual**, then checks the signatures and running executables on both. It updates the
apps in place to preserve workspace data. A failed install or verification fails the command.

## Screen captures

[tests/ui/screen_gallery](../../tests/ui/screen_gallery/README.md)

## Non-UI suite

Run `tests/run.sh non-ui` for the Rust workspace and its integration tests while using the
MacBook. This runs the same non-UI group as the full suite. It skips both platform galleries and leaves the VM, simulator, and review apps alone.

## Focused tests

**Rust library test**

```sh
cargo test --lib -- --list
```

Replace `TEST_NAME` with the full name of a non-UI test from the list.

```sh
cargo test --lib TEST_NAME -- --exact
```

**iPhone simulator test**

UI and capture tests clone **Agent Test Template**. The runner shuts down the template before
cloning it and deletes each clone after testing. Use **Agent Manual** for [manual testing](../development/README.md#simulator).

```sh
tests/run.sh iphone
```

## Lint

```sh
tests/lint/run.sh
```

## Mac VM setup

Use an Apple silicon Mac running macOS Tahoe or later for host-only networking. Keep the Tahoe
base image in Tart's default store, `~/.tart`. Clone it for Agent so other projects can reuse it.
On a fresh installation, run:

```sh
brew install openai/tools/tart
tart clone ghcr.io/cirruslabs/macos-tahoe-base:latest macos-tahoe-base
tart clone macos-tahoe-base agent-mac-xctest
tart set agent-mac-xctest --cpu 2 --memory 6144 --display 1440x900pt
```

Run `tart run agent-mac-xctest` once to prepare the template. In the guest, choose
Appearance → Dark and install full Xcode in Applications. Select it with
`sudo xcode-select -s /Applications/Xcode.app/Contents/Developer`. Open Xcode, review the
license and finish first launch. Verify with `xcodebuild -checkFirstLaunchStatus`.
The gallery uses Accessibility to position the window. Keep the template free of test data.
Shut it down before running tests. Use the same Xcode build on the host and guest.

Run `tests/run.sh prepare-mac` once to save a clean, suspended clone called
`agent-mac-ready`. Setup uses empty shared folders. Each test run resumes a disposable
copy and sets its clock from the host. This needs passwordless sudo for `/bin/date`
inside the disposable guest. The original template stays stopped.

After updating the template, or if Tart cannot restore the snapshot after a system
update, remove only the generated snapshot with `tart delete agent-mac-ready` while
tests are idle. Run `tests/run.sh prepare-mac` again. Without a snapshot the runner
boots a fresh clone of `agent-mac-xctest`.

## Test runner

| Command                | What runs                            | Output                                          |
| ---------------------- | ------------------------------------ | ----------------------------------------------- |
| `tests/run.sh`         | Both UI platforms and non-UI tests   | Publish the gallery and verify review apps      |
| `tests/run.sh mac`     | Mac only                             | Keep `run-1/mac` in the dated run folder        |
| `tests/run.sh iphone`  | iPhone only                          | Keep `run-1/iphone` in the dated run folder     |
| `tests/run.sh gallery` | Mac, then iPhone                     | Publish the gallery and leave review apps alone |
| `tests/run.sh non-ui`  | Rust tests outside the two UI groups | Print results in the terminal                   |

Append a scenario to either single-platform command to run it alone. For example,
`tests/run.sh iphone join_workspace` uses one simulator. See the
[gallery guide](../../tests/ui/screen_gallery/README.md) for the scenario names.

Single-platform runs leave the combined gallery intact. The runner prints the dated run folder.

While the disposable VM starts, the host builds the `macos` XCTest target with two build
jobs and reuses Xcode's cache in `.build/xctest-macos`. It also compiles the window and
comparison tools. The guest checks the Xcode version and copies the products from the
read-only input folder. It uses its own desktop and clipboard, a 2× display and Display P3.
Only the capture folder is writable on the host.
Rust launches Agent with a temporary home and limits network connections to localhost.
XCTest attaches to that instance. The runner deletes the clone after the run.

The suite lock protects the fixed Tart name `agent-mac-test-run`. The host records the clone's
MAC address in `.build/tests/`. Before cloning again it stops and deletes a leftover VM
only if the address matches. If the record is absent or differs, inspect the VM before removing
it. This includes a crash between cloning and recording the address.

The full suite builds the shared Rust gallery runner once so both UI groups can start
without waiting for Cargo to build the other tests. It then starts all three groups
concurrently. The iPhone gallery builds its XCTest
bundle once and boots one simulator at a time. The first runs Welcome, Secret key and Workspace
roles while the second starts and runs Join workspace. Each has its own app data, clipboard
and test service.

XCTest writes iPhone results to `run-<number>/diagnostics/iphone/*.xcresult`. These bundles
survive publication. Mac result bundles stay on the disposable guest and disappear on deletion.
Before cloning, the runner registers a unique simulator name under
`.build/tests/simulators/`. It checks these names on exit and before the next iPhone run.
Use `tests/run.sh iphone` for crash recovery. Direct Cargo runs lack the suite lock and registry.

The non-UI group runs at background priority during a full run so the MacBook can schedule
desktop work first. A standalone `tests/run.sh non-ui` keeps its usual priority.

The host measures WindowServer response time throughout the full suite. A missed 350 ms
deadline stops the suite's process group with status 75 and cleans up its registered simulators.

For a failure, inspect `mac.log`, `local.log`, or `iphone.log` under
`.scratch/YYYY-MM-DD-HH-mm-tests/run-<number>/`. The runner prints the path.

If Tart reports `Failed to create a vmnet network for host-only networking: general failure`,
pause VM launches for at least 65 seconds, then rerun the command. In
[two benchmark series](../../logs/2026-12-13-20-56-tart-network-startup.md), macOS
retired the network service about a minute after the last failed request.

## Suite timings

Use `tests/run.sh` to measure normal development runs. The shared runner build happens
first. The longest of the three parallel groups determines when gallery publication starts.
Review app verification follows publication. The full suite time includes all these steps.
The first run after a source change can include extra compilation. Keep warm runs separate.

Use `tests/run.sh gallery` to measure each platform separately. The command prints elapsed
times and the slowest completed WindowServer query. The latter measures how quickly macOS
answered a window list request while the tests ran.

Open `run-1/mac.log` and `run-1/iphone.log` in the printed folder. Each `xcodebuild` duration
includes the XCTest case. Compare it with the duration on the corresponding `Test Case` line
to estimate how much time the command spent outside the case. The Mac build overlaps VM startup.
Mac launch times include window positioning. On iPhone, XCTest launches the app inside the case.
Times from concurrent simulators overlap. Use the group elapsed time for the total.
