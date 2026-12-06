# Rename the shared app background

## Context

The shared SwiftUI view draws the background on Mac and iPhone.

## Decisions

Call the view `AppBackground`. The Mac entry point owns window behavior.

## Changes

Renamed the view and its file. Updated both app entry points and the Apple build script.

## Verification

Built Agent for macOS and the iOS Simulator.
