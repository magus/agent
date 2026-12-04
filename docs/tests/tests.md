# Tests

## Set up the test desktop on a new Mac

1. **In your usual login**, install the [Apple build prerequisites](../../packaging/apple/README.md),
   including your Developer ID Application signing identity, Node.js/npm, Rust, Python, Xcode,
   and the iOS 26.5 simulator runtime. The suite uses an iPhone 17e.
2. Open **System Settings → Users & Groups → Add User**. Choose **Standard**. Set the account
   name to exactly `tests` and give it a password.
3. Sign into `tests` and finish macOS onboarding. **While signed into this account**, open
   **System Settings → Privacy & Security**. Enable **Terminal** in both **Accessibility** and
   **Screen & System Audio Recording**. If Terminal is missing, use **+** to add
   `/System/Applications/Utilities/Terminal.app`. Quit and reopen Terminal if macOS asks.
4. Use Fast User Switching to return to your usual account **while keeping `tests` logged in**.
   If the switcher is missing, search System Settings for **Fast User Switching** and add it to
   the menu bar. [Apple’s user switching instructions](https://support.apple.com/guide/mac-help/mchlp2439/mac)

## Run the suite from your usual login

From the repository root, run:

```sh
tests/run.sh
```

Your first run starts a Terminal worker in the background `tests` login. If `sudo` prompts,
enter **your administrator password**. Leave that Terminal window open. Later runs reuse the
worker without a password, including after a test failure. After a restart or logout, sign into
`tests`, switch back to your usual account, and run the same command.

Your usual account builds both signed apps and the Rust test executable. The worker reads that
executable, the Mac app, and fixtures from the checkout. Give the `tests` account read access
to the checkout and build products. The signing identity stays in your usual account.

From the repository root, the launcher calls `cargo test --workspace --no-run` to build the test
executables. It then starts two groups at the same time:

- The worker runs the compiled library test executable with the filter `::mac_ui::`.
- Your login runs `cargo test --workspace --no-fail-fast -- --skip ::mac_ui::`.

A plain `cargo test --workspace` starts the tests in the calling login. It has no step that
sends Mac UI tests to the worker. Those tests check the desktop and fail in your usual login.

Tests with `::mac_ui::` in their Rust module
path run on the background desktop. This includes interaction tests, saved conversation, and
Mac gallery captures. Put new tests that open Mac windows in one of these modules. The Mac app
launcher also checks the desktop before starting the app. All other tests, including the
disposable iPhone simulators, run under your usual login.

The command prints the batch directory, timings, and the combined gallery path. Each run has
`local.log` and `mac.log`. The first line of `mac.log` points to the worker's live stdout
and stderr files. The suite fails if either group fails. Run `tests/run.sh 4` to
check four consecutive passes. The batch stops at the first failed run.

If a Mac test cannot click or capture a window, check Terminal's Accessibility and Screen
Recording grants under `tests`. Switch back to your own desktop before running tests.
Switching to the test desktop during a worker command cancels it.

## Send a command to the running worker

From your usual login, pass the executable followed by its arguments:

```sh
python3 tests/ui/worker/command_worker.py /usr/bin/id -un
python3 tests/ui/worker/command_worker.py /usr/bin/printf '%s\n' 'two words'
```

The job runs as `tests`, in the submitting shell's working directory. The client returns the
job's stdout, stderr, and exit status. Ctrl-C cancels the job. The worker accepts connections
from the account that owns the local queue. Each command gets the worker's environment. Pass
`/usr/bin/env NAME=value executable ...` to supply a variable for that job.

## Focused tests

For a focused local simulator test, select its flow by directory name:

```sh
AGENT_TEST_LOCAL_SIMULATOR=1 AGENT_GALLERY_SCREEN=write_a_message \
  cargo test --lib service::screen_gallery::iphone::gallery_conversations -- --exact
```

Review the Mac and iPhone [screen gallery](../../tests/ui/screen_gallery/README.md) after a UI change.

## Formatting and Clippy

Run formatting and Clippy separately:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```
