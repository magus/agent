# `agent`

A Mac and iPhone agent with Mac desktop control, written in
[rust](https://rust-lang.org/) and [swift](https://www.swift.org/).

> [see how the desktop service works](src/desktop_service/README.md)

## setup

1. Install [rust](https://rust-lang.org/tools/install/)
2. Install [Xcode](https://developer.apple.com/xcode/)
3. Open Xcode and install macOS support when prompted
4. Install [Metal toolchain](https://developer.apple.com/documentation/xcode/downloading-and-installing-additional-xcode-components)

   ```sh
   sudo xcode-select --switch /Applications/Xcode.app/Contents/Developer
   xcodebuild -downloadComponent MetalToolchain
   ```

5. Initialize submodules after cloning

   ```sh
   git submodule update --init --recursive
   ```

6. Set up a Developer ID Application certificate in Keychain for
   [app signing](packaging/macos/README.md#signing-and-permissions)

## development

Build the [native Mac or iPhone client](packaging/apple/README.md).

Run the Mac app

```sh
packaging/macos/app.sh
open dist/Agent.app
```

## permissions

1. Open **System Settings → Privacy & Security**.
2. Add `Agent.app` to **Accessibility** and **Screen & System Audio Recording** and enable both.
3. Quit and reopen `Agent.app`
4. Open **Agent → Desktop Permissions…**, choose **Check capture**, and confirm the preview.

Allow the additional screen-capture confirmation if macOS shows it when capturing.
Desktop control works whether the Mac is locked or unlocked. Each result reports the lock state.
It never unlocks the Mac. While unlocked, its input moves the pointer and focus of whoever is using it.

## devices

Open **Devices…** from the settings (gear) menu, or the Agent menu on the Mac, to pair devices and revoke access.
Pairing is directional and requires approval on the target.
See [direct tool calls](src/agent/devices/README.md) to run commands and desktop actions without a model.

## chat

Connect to a [central service](docs/central-service.md#startup), then sign in through
**ChatGPT account…** in the settings (gear) menu once per workspace. Devices with Admin access to that workspace share its ChatGPT connection and conversation history.
Choose a conversation and model, then send a task. When the model asks a question with buttons,
click an answer or type a reply. Paired clients see the same selection.
**Devices** shows each device by name.
Enabled devices show a checkmark and full contrast; disabled devices are gray.
Click a device to change its access for the conversation. Each tool call names its device.
Chat works from any connected device, even when no devices are enabled for tools.

**Conversation settings…** in the settings (gear) menu (⌘, on the Mac) sets the model, reasoning level, and enabled devices for new
conversations started from this device. Automatic reasoning uses the model’s default. Existing conversations are unchanged.

Conversation text can be selected and copied, and code blocks have a Copy button. On the Mac, typing from
non-text controls focuses the composer, Shift+Esc focuses it, Tab moves on to the next control, Enter sends,
and Shift+Enter adds a newline;
on iPhone, Return adds a newline, the send button sends, and dragging the conversation down hides the keyboard.
With an empty textbox during a task, the send icon becomes Stop. On the Mac, ⌘. also stops the reply and
⌘F searches conversation titles.
Closing the app does not stop a task. After an interruption,
**Retrieve results** reads the original requests without repeating them.

## source

- `src/clients/apple/` owns the native Mac and iPhone interfaces.
- `src/agent/client/` owns shared service clients and message delivery.
- `src/agent/service/` owns execution, ChatGPT credentials, and conversation persistence.
- `src/agent/devices/` owns pairing, transport, and local tool execution.
- `src/agent/protocol/` owns shared message and conversation data.
- `src/agent/platform/` owns shared OS facilities.

The native launcher starts the interface or forwards commands to the independent Rust service binary.
The Swift interfaces use the shared Rust static library. The client and service do not import each
other's implementation.

## Tests

### Set up the test desktop on a new Mac

1. **In your usual login**, install the [Apple build prerequisites](packaging/apple/README.md),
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

### Run the suite from your usual login

From the repository root, run:

```sh
tests/ui/worker/run.sh
```

Your account builds or reuses the signed apps. On the first run, the script starts a Terminal
worker on the `tests` desktop. If `sudo` prompts, enter **your administrator password**.
The worker copies the source and signed apps into its own cache and runs
`cargo test --workspace`. The checkout, Rust toolchain, Cargo registry cache and Node installation
must be readable by `tests`. Keep the signing identity in your usual account.

Your terminal prints the run directory, progress, and final result. Leave the worker’s Terminal
window open in `tests`. It waits between runs and stays available after failures. Later runs
reuse it without a password. Switching to the `tests` desktop during a run stops the batch.

- **After a restart or logout**, sign into `tests`, switch back to your own account, and run the
  same command. The account and its privacy grants persist.
- **If the worker window was closed**, run the same command. Starting another worker may prompt
  for your administrator password again.
- **If Accessibility or window capture fails**, check Terminal’s two privacy grants in the
  `tests` account, switch back to your own account, and run the command again.
- **To verify four consecutive passes**, use `tests/ui/worker/run.sh 4`. The first failure
  stops the batch.

Mac UI tests launch isolated app instances against loopback services. Tests that use keyboard
focus take turns. The iPhone gallery runs workspace and conversation flows on separate
disposable simulators. The send-message integration test has its own simulator and service.
The saved-conversation integration test starts its own real service and reads a saved reply.

Review the Mac and iPhone [screen gallery](tests/ui/screen_gallery/README.md) after a UI change.

To run one scenario directly, use an off-console Terminal in the `tests` login:

```sh
cargo test --lib service::mac_ui::startup::startup_error -- --exact
AGENT_GALLERY_SCREEN=read_formatted_markdown cargo test --lib screen_gallery
cargo test --lib service::saved_conversation_test::saved_conversation -- --exact
```

Run formatting and Clippy separately:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```

## packaging

[packaging/macos/](packaging/macos/README.md)

## version

Install `cargo set-version` from [cargo-edit](https://github.com/killercup/cargo-edit)

```sh
cargo install cargo-edit --locked --no-default-features --features set-version
```

```sh
cargo set-version -p agent --bump patch --offline
cargo set-version -p agent --bump minor --offline
cargo set-version -p agent --bump major --offline
cargo set-version -p agent 0.1.0 --offline
cargo set-version -p agent --bump minor --offline --dry-run
```
