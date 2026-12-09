# Tests

## Full suite

Run from the repository root in your usual macOS login. On a new Mac, follow
[test desktop setup](#test-desktop-setup) first.

```sh
tests/run.sh
```

To check four consecutive runs, use `tests/run.sh 4`. It stops at the first failure.
After all runs pass, the installer checks build inputs again, reuses current signed builds,
and installs Agent in `dist/Agent.app` and on
**Agent Manual**, then checks the signatures and running executables on both. It updates the
apps in place to preserve workspace data. A failed install or verification fails the command.

## Screen captures

[tests/ui/screen_gallery](../../tests/ui/screen_gallery/README.md)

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
cloning it and deletes the clone after testing. Use **Agent Manual** for [manual testing](../development/README.md#simulator).

```sh
cargo test --lib service::screen_gallery::iphone:: -- --list
```

Replace `TEST_NAME` with the full name of an iPhone test from the list.

```sh
AGENT_TEST_LOCAL_SIMULATOR=1 cargo test --lib TEST_NAME -- --exact
```

## Lint

```sh
tests/lint/run.sh
```

## Test desktop setup

1. **In your usual login**, complete [docs/setup](../setup/README.md).

2. Open **System Settings → Users & Groups → Add User**. Choose **Standard**. Set the account
   name to exactly `tests` and give it a password.

3. Sign into `tests` and finish macOS onboarding. **While signed into this account**, open
   **System Settings → Privacy & Security**. Enable **Terminal** in both **Accessibility** and
   **Screen & System Audio Recording**. If Terminal is missing, use **+** to add
   `/System/Applications/Utilities/Terminal.app`. Quit and reopen Terminal if macOS asks.

4. Use Fast User Switching to return to your usual account **while keeping `tests` logged in**.
   If the switcher is missing, search System Settings for **Fast User Switching** and add it to
   the menu bar. [Apple’s user switching instructions](https://support.apple.com/guide/mac-help/mchlp2439/mac)

On the first run, enter your administrator password if `sudo` prompts. Leave the worker’s
Terminal window open. After a restart or logout, sign into `tests` and switch back to your
usual account before running the suite.

## Test runner

Your usual account builds and signs the apps. It runs the Rust and iPhone simulator tests.
The background `tests` account needs read access to the checkout and build products.

The worker runs Mac UI tests on the background desktop. Put tests that open Mac windows in a
Rust module with `::mac_ui::` in its path so the runner sends them to the worker.
Switching to the test desktop during a run cancels the worker command.

For a failure, open `mac.log` or `local.log` in the dated `test-suite` folder printed by the
suite under `.scratch/`. The worker prints the path to its live output and keeps it on failure.

To check the worker from your usual login, run

```sh
python3 tests/ui/worker/command_worker.py /usr/bin/id -un
```

It should print `tests`.
