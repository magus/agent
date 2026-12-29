# macOS packaging

Complete [docs/setup](../../docs/setup/README.md).

Run from the repository root on macOS 15+ with Node.js and npm installed.

```sh
./packaging/macos/app.sh
open .build/native/macos/development/Agent.app
```

The script runs the shared [native Apple build](../apple/README.md) for Apple silicon with a macOS 15
deployment target. The build uses `Agent.app.template/Contents/Info.plist`, fills in the Cargo package
version, and signs the native interface, independent service, and desktop helper.
Use `./packaging/macos/app.sh --debug` to include the debug overlay at that same path.
Omit the flag to build without it.

Run `./packaging/macos/app.sh --distribution` to build `.build/native/macos/distribution/Agent.app`
without the signed development marker. This leaves the development app in place.

## Signing and permissions

The script selects the sole Developer ID Application certificate. If several are available,
set `AGENT_SIGNING_IDENTITY` to the chosen name. Ad-hoc signing is not supported.

The app identifier is `com.iamnoah.agent`. The helper uses `com.iamnoah.agent.desktop_service`.
Keep these identifiers and the signing identity stable across builds. Install and launch one app
copy at a stable location before granting permissions. Building does not update an installed copy.

Launch through `open` so macOS attributes permission use to Agent.app.
See [desktop service](../../src/desktop_service/README.md) for the helper and its requests.

## Deploy to another Mac

From the repo root, use the logged-in user and the destination's Tailscale name.

```sh
export CARGO_TARGET_DIR="$PWD/.build/cargo"
cargo run -p deploy -- user@mac
```

The command builds and signs Agent. Append a path to `Agent.app` to send an existing build.
If the builder is replacing that copy, wait for it to finish and retry.
Both Macs need Apple silicon. The sender needs the Tailscale CLI and SSH access.
No Agent pairing or workspace is required.

The [installer](deploy.rs) checks the new app and the copy at `~/Applications/Agent.app`.
Both must be development builds signed by team `78Z6KJV687`. Keep the
[workspace service](../../docs/central-service.md#startup) outside the app.

Restarting Agent can interrupt tools and transfers. Within 30 seconds the new app must
stay running for 10 seconds, and its helper must start. If startup fails, the installer restores
the old app. Later crashes need a new deployment.

The installer cannot check Accessibility and Screen Recording, since macOS shows them only to Agent.
Builds with the same signing identity keep them. After a deployment, take a screenshot through Agent
or open **Agent → Settings…**. See the [VM tests](../../docs/tests/tests.md#remote-app-updates).

### Check a disconnected deployment

Once started, the installer can finish without SSH. Check the log before retrying.
Replace `ID` with the ID printed by the command.

```sh
tailscale ssh user@mac 'cat ~/Library/Logs/Agent-deploy-ID.log'
```

Look for `Installed` or `Restored the previous build`. If power loss or an installer crash
interrupts recovery, check `~/Applications/Agent.app` and `~/Applications/.agent-deploy-ID/Agent.app`.

### Tailscale SSH sign-in

If Tailscale [asks you to sign in][ssh-check], leave SSH running. Open the printed link
in Chrome if it does not open automatically. Confirm the destination Mac. For the Mac mini,
follow the [standing sign-in approval](../../AGENTS.md#mac-mini-ssh-sign-in).
The account owner handles any phone prompt, security key or other personal challenge.

[ssh-check]: https://tailscale.com/docs/features/tailscale-ssh#configure-tailscale-ssh-with-check-mode

## Notarization

```sh
./packaging/macos/app.sh --notarize
```

This submits the distribution build to Apple, staples the approval ticket and verifies the result.
Without `--notarize`, the build is signed only. Notarization does not grant desktop permissions.

The default Keychain profile is `apple-notary`. Create it once if needed.

```sh
xcrun notarytool store-credentials apple-notary
```

The command prompts for credentials. `AGENT_NOTARY_PROFILE` is an optional override.
