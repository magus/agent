# markdown-gallery-tests

## Context

Exercise visible Markdown formatting and horizontal JSON scrolling in the real app on both platforms.

## Decisions

- Keep the JavaScript tests beside the renderer and register their Rust entry point with Cargo.
- Try a Mac XCTest capture against an existing reference before changing the Mac gallery driver.

## Changes

- Register `assets/markdown/renderer.test.rs` as the Cargo integration target `markdown`.
  Exclude test files from the Apple renderer build inputs.
- Add real-app Markdown and scrolled JSON captures for Mac and iPhone. Replace the isolated
  WebKit layout harness with those captures.

## Verification

- Verified the four screenshots visually and reran the filtered gallery against them. Both
  platforms matched. All five Node tests passed through Cargo.
- After macOS UI automation approval, XCTest found the saved-chat fixture. With Agent behind
  another window, the screenshot contained the covering app. Activating Agent captured the
  correct 2000 × 1480 window, but 719,091 pixels differed from the inactive-window reference.
  Keep the current Mac window capture. The pilot used scratch files and XCTest attachments.
- In the full run, all four Markdown references matched. One other iPhone reference differed:
  the sheet drag handle on the denied workspace request. The library reported 131 passed and
  one failed. The Mac sign-out confirmation also differed on an earlier run and passed on rerun.
- Changed the Markdown package test command to `node --test`. Cargo ran all five JavaScript
  tests through the existing package runner.
- Compared `workspace/denied` on disposable iPhone 17e simulators running iOS 26.5.
  Commit `228e77a` reproduced the same missing drag handle (1,595 pixels); the working tree
  matched the reference. The first committed run stopped at an earlier Close button.
  The handle mismatch predates the Markdown changes. Its exact trigger remains unknown.

## Follow-ups

- Track intermittent failures across the full Cargo suite in `TODO.md`. The iPhone denied
  request and Mac sign-out confirmation are two known cases. Verify four consecutive
  full-suite passes without retries.
