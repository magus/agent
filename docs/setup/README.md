# setup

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
   [app signing](../../packaging/macos/README.md#signing-and-permissions)

7. Install `python@3.14` and `fnm` with [Homebrew](https://brew.sh/)

   ```sh
   brew install python@3.14 fnm
   ```

8. Add this line to `~/.zshrc` to enable `fnm` in `zsh`

   ```sh
   eval "$(fnm env --use-on-cd)"
   ```

   Open a new terminal to load the change.

9. From the repository root, install Node.js and npm using the version in [.node-version](../../.node-version).

   ```sh
   fnm install --use
   ```

10. Install the iOS 26.5 simulator runtime (e.g. iPhone tests)

    ```sh
    xcodebuild -downloadPlatform iOS -buildVersion 26.5
    ```

    Run `xcrun simctl list runtimes` and check that it lists iOS 26.5 as available.
