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
Shut it down before running tests.

## Test runner

| Command                | What runs                            | Output                                          |
| ---------------------- | ------------------------------------ | ----------------------------------------------- |
| `tests/run.sh`         | Both UI platforms and non-UI tests   | Publish the gallery and verify review apps      |
| `tests/run.sh mac`     | Mac only                             | Keep `run-1/mac` in the dated run folder        |
| `tests/run.sh iphone`  | iPhone only                          | Keep `run-1/iphone` in the dated run folder     |
| `tests/run.sh gallery` | Mac, then iPhone                     | Publish the gallery and leave review apps alone |
| `tests/run.sh non-ui`  | Rust tests outside the two UI groups | Print results in the terminal                   |

Single-platform runs leave the combined gallery intact. The runner prints the dated run folder.

The host builds Agent. Each Mac run boots a disposable clone of `agent-mac-xctest` with a
read-only input directory and a writable capture directory. The guest has its own desktop and
clipboard. It selects a 2× display and Display P3, then builds the `macos` XCTest target once.
Rust launches Agent with a temporary home and limits network connections to localhost.
XCTest attaches to that instance. The runner deletes the clone after the run.

The suite lock protects the fixed Tart name `agent-mac-test-run`. The host records the clone's
MAC address in `.build/tests/`. Before cloning again it stops and deletes a leftover VM
only if the address matches. If the record is absent or differs, inspect the VM before removing
it. This includes a crash between cloning and recording the address.

The full suite starts all three groups concurrently. The iPhone gallery builds
its XCTest bundle once. One disposable simulator tests Welcome and Secret key while another
tests Join workspace and Workspace roles. Each has its own app data, clipboard, and test service.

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
