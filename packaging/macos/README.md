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

The app identifier is `com.iamnoah.agent`; the helper uses `com.iamnoah.agent.desktop_service`.
Keep these identifiers and the signing identity stable across builds. Install and launch one app
copy at a stable location before granting permissions. Building does not update an installed copy.

Launch through `open` so macOS attributes permission use to Agent.app.
See [service commands](../../src/desktop_service/README.md) for runtime requests.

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
