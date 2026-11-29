# Native test entry point

## Context

The main README listed the Rust tests. The macOS startup-error check lived in a separate suite
and still expected the app to display the raw diagnostic.

## Decisions

Run Rust, renderer, and Apple UI checks through one command. Keep the layout assertions inside
the app’s web view, where they can measure rendered text and scrolling.

## Changes

Added `make test`. Updated the startup assertion and native bridge fixtures. Apple checks use
the normal bundle identifier and the iPhone check uses a disposable simulator.

## Verification

Rust formatting and Clippy passed. All 85 Rust tests, five renderer tests, twelve macOS UI
scenarios, and the iPhone simulator layout check passed. The macOS suite also passed with
temporary test preferences.
