# shared-ios-ui-test-project

## Context

The layout and gallery suites shared an Xcode project under the layout tests.

## Decisions

- Keep the shared project under `tests/ui/` and each suite's sources with its tests.

## Changes

- Moved the project to `tests/ui/UITests.xcodeproj` and named its target and scheme `UITests`.
- Moved renderer tests to `tests/ui/markdown_renderer/` and updated their Mac and simulator callers.
- Moved the gallery and reference PNGs to `tests/ui/screen_gallery/`. Updated the simulator project,
  Mac driver, Cargo module, comparator, report generator, and documentation to use that path.

## Verification

- Xcode built the UITests bundle for the iOS Simulator with both suites and their resources.
- Cargo compiled the gallery tests. The comparator matched the existing saved-conversation
  capture to its relocated reference on both Mac and iPhone.
