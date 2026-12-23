# Native Apple builds

[docs/setup](../../docs/setup/README.md)

All targets build for development by default. On Mac, `--distribution` and `--notarize`
write a separate, optimized app for distribution.

| Target    | Build        | App                                             |
| --------- | ------------ | ----------------------------------------------- |
| Mac       | Development  | `.build/native/macos/development/Agent.app`     |
| Mac       | Distribution | `.build/native/macos/distribution/Agent.app`    |
| Simulator | Development  | `.build/native/simulator/development/Agent.app` |
| iPhone    | Development  | `.build/native/iphone/development/Agent.app`    |

## Check which build is running

Every build has a label with its version, build time and commit, such as
`0.1.0 · 2026-12-22 23:15 · 985bcf8-dirty`. The build prints the label when it finishes.

| Where                                       | Builds                           |
| ------------------------------------------- | -------------------------------- |
| iPhone **Settings → Apps → Agent**          | All iPhone builds                |
| Tap the ladybug to open **Developer Tools** | iPhone and Mac, with `--debug`   |
| Mac menu bar, **Agent → About Agent**       | All Mac builds                   |

`-dirty` means app sources or packaging had uncommitted changes. The label describes the last
time the app was compiled. A Mac or simulator build with unchanged inputs reuses the signed
app and keeps its label, even after a commit.

## Debug overlay

Add `--debug` to include the floating ladybug. Omit it to build without the debug sources.
The flag does not change the output path or signing.

Build and run on the Mac and Agent Manual together.

```sh
python3 packaging/apple/install_review_apps.py --debug
```

Drag the ladybug to any edge. Tap it and choose **Replay Welcome**. The button returns when
the greeting ends or you skip it. Both workspace buttons in the preview reopen the tools.
Choose **Return to Workspace** or **Exit Preview** to return to the previous screen.
**Hide Debug Button** lasts until the next launch.

## Mac

```sh
packaging/apple/build_app.py macos
open .build/native/macos/development/Agent.app
```

`packaging/macos/app.sh` runs the same build and accepts the same flags.
If Agent is running, quit and reopen it to use the new build.

Sign, notarize, and staple using the existing `apple-notary` Keychain profile

```sh
packaging/apple/build_app.py macos --notarize
```

## Renderer tests

```sh
npm --prefix assets/markdown ci --ignore-scripts
cargo test --test markdown
```

These check formatting, unsafe content, and incremental parsing.

## Screen captures

[docs/tests/tests.md](../../docs/tests/tests.md)

## iPhone Simulator

[Build and launch Agent on the manual simulator](../../docs/development/README.md#simulator).

## iPhone

### Install over Tailscale

From the repo root, replace `my-iphone` with the phone's name in `tailscale status`.

```sh
packaging/apple/install_iphone.py my-iphone --debug
```

Open the printed link in Safari on that iPhone. Tap **Install Agent**, confirm, then open
Agent from the Home Screen. Leave the command running until the download finishes.
Press Control-C to stop early. Omit `--debug` for a standard build.

The Mac and phone must be online on the same tailnet. Enable HTTPS in Tailscale and
Developer Mode on the phone. The signing profile must include the phone. The command builds
and signs Agent, then serves the package to the selected phone for one hour. It leaves
an existing HTTPS route alone. No public upload or permanent server is required.

### Install with Xcode

Use an installed provisioning profile for Agent or a wildcard profile from the existing Apple team.
The profile must include the phone and have a matching signing certificate in Keychain.

```sh
rustup target add aarch64-apple-ios
packaging/apple/build_app.py iphone --debug
xcrun devicectl device install app --device <device-id> .build/native/iphone/development/Agent.app
xcrun devicectl device process launch --device <device-id> com.iamnoah.agent
```

The build selects a matching installed profile. Connect and unlock the phone, and enable Developer
Mode before installation. Simulator checks do not establish physical-device behavior.

## App sources and artwork

Both apps compile Swift files under `src/clients/apple/shared/`. Each also compiles its own
`macos/` or `ios/` directory, including subdirectories. Add named images to
`assets/Agent.xcassets/` so SwiftUI can load them on both platforms.

`assets/Agent.icon` is the shared Icon Composer document. The build uses Xcode's `actool` to generate
platform icons and merge their metadata into the bundle. Apple applies the mask and generates the
legacy Mac `.icns` fallback.

`assets/Agent.icon/Assets/agent-icon-square.svg` is the app-icon source of truth. Edit that file,
not the adjacent PNG. The builder regenerates the PNG when it is missing or its inputs change.
The generated PNG is checked in so the document also opens directly in Icon Composer.

To regenerate it without building the app

```sh
python3 packaging/apple/render_icon.py
```

The export uses resvg 0.45.1, installed through Cargo into `.build/tools/` on first use. Later
exports reuse that pinned tool. Python runs the export; no Node.js wrapper is needed.
We use a raster layer because importing the SVG directly into Icon Composer loses filter softness.
`assets/agent-icon.svg` is the original standalone rounded artwork, not the app build input.
