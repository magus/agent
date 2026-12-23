# development

Complete the setup in [docs/setup](../setup/README.md).

Run the commands from the repository root.

## Update both local apps

Run `python3 packaging/apple/install_review_apps.py` to build, install, and verify the MacBook app and
Agent Manual. This command skips the test suite. The full suite performs the same installation
after its tests pass. Add `--debug` to the installer to include the
[debug overlay](../../packaging/apple/README.md#debug-overlay).

## macOS

1. Build Agent

   ```sh
   packaging/macos/app.sh
   ```

2. Open Agent

   ```sh
   open .build/native/macos/development/Agent.app
   ```

[Deploy to another Mac](../../packaging/macos/README.md#deploy-to-another-mac)

## iPhone

### simulator

1. In Xcode, choose **Xcode → Open Developer Tool → Device Hub**

2. Select **Agent Manual** and click **Start**.

   On a new Mac, rename an existing iPhone 17e simulator to **Agent Manual**.
   If none exists, add one in [Device Hub](https://developer.apple.com/documentation/xcode/managing-your-simulated-and-physical-devices-in-device-hub).

3. Install the Rust target for the simulator

   ```sh
   rustup target add aarch64-apple-ios-sim
   ```

4. Build Agent for the simulator

   ```sh
   packaging/apple/build_app.py simulator
   ```

5. Find the identifier beside **Agent Manual**

   ```sh
   xcrun simctl list devices booted
   ```

6. Install and launch Agent

   Replace `SIMULATOR_ID` in both commands with the identifier from step 5.

   ```sh
   xcrun simctl install SIMULATOR_ID .build/native/simulator/development/Agent.app
   xcrun simctl launch SIMULATOR_ID com.iamnoah.agent
   ```

   Agent opens in Device Hub.

### Install remotely

After pairing and setting up signing, you can [install over Tailscale](../../packaging/apple/README.md#install-over-tailscale).
Replace `my-iphone` with the phone's Tailscale name and open the printed link in Safari.

```sh
packaging/apple/install_iphone.py my-iphone --debug
```

### physical

1. Connect your iPhone to your Mac and unlock it

2. In Xcode, choose **Xcode → Open Developer Tool → Device Hub** and pair the iPhone

   Enable **Developer Mode** on the phone when prompted.

3. Install a provisioning profile on your Mac that includes your iPhone and covers
   `com.iamnoah.agent`

   Install the matching signing certificate in Keychain.

4. Install the Rust target for iPhone

   ```sh
   rustup target add aarch64-apple-ios
   ```

5. Build Agent for the phone with the [debug overlay](../../packaging/apple/README.md#debug-overlay)

   ```sh
   packaging/apple/build_app.py iphone --debug
   ```

6. Find your iPhone’s identifier in the paired device list

   ```sh
   xcrun devicectl list devices
   ```

7. Install and launch Agent

   Replace `DEVICE_ID` in both commands with the identifier from step 6.

   ```sh
   xcrun devicectl device install app --device DEVICE_ID .build/native/iphone/development/Agent.app
   xcrun devicectl device process launch --device DEVICE_ID com.iamnoah.agent
   ```

   Agent opens on your iPhone.
