#!/bin/bash
# The guest disk and XCTest container belong to this run's disposable clone.
set -euo pipefail
cd '/Volumes/My Shared Files/input'

defaults write com.apple.Accessibility PrefersNonBlinkingCursorIndicator -bool YES
xcodebuild -checkFirstLaunchStatus

workspace=$(mktemp -d)
ditto tests "$workspace/tests"
export AGENT_TEST_MAC_APP=/private/tmp/Agent.app
ditto Agent.app "$AGENT_TEST_MAC_APP"

cd "$workspace"
export AGENT_GALLERY_DIR='/Volumes/My Shared Files/output'
swiftc tests/ui/mac_vm/prepare_window.swift -o prepare_window
'/Volumes/My Shared Files/input/gallery-tests' ::screen_gallery::macos:: --test-threads=1 --nocapture
