# apple build inputs

## Context

Adding a screen or its artwork should not require a packaging edit.

## Decisions

- Compile shared Swift sources with each platform's own entry point and views.
- Keep screen artwork in Agent.xcassets and the system icon in Agent.icon.
- Use the same target settings for the app, its resources, and the Mac helper.
- Each platform case sets its minimum OS version, SDK, and compiler targets.

## Changes

- Discover nested Swift files and snapshot the app catalog for the asset compiler.
- Build and package the Mac executables separately from compiling the SwiftUI app.

## Verification

- Rebuilt both iOS targets through their separate cases.
- Built and verified the signed Mac, iPhone Simulator, and physical-iPhone bundles. Each
  compiled catalog contained both Welcome images. The Mac bundle contained all three executables.
- The Mac and simulator receipts listed their own platform sources and the shared sources.
- Added a temporary nested iOS view and image, edited them, then removed them. Each change
  rebuilt the simulator app. Both unchanged builds reused the signed app. Inspected Assets.car
  to confirm the image appeared on addition and disappeared on removal.
