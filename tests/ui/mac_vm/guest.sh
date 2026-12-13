#!/bin/bash
# The guest disk and XCTest container belong to this run's disposable clone.
set -euo pipefail
cd '/Volumes/My Shared Files/input'

defaults write com.apple.Accessibility PrefersNonBlinkingCursorIndicator -bool YES
xcodebuild -version | diff -u xcode-version -

workspace=$(mktemp -d)
ditto tests "$workspace/tests"
ditto Debug "$workspace/Debug"
cp macos.xctestrun prepare_window require_guest_desktop compare "$workspace/"
export AGENT_TEST_MAC_APP=/private/tmp/Agent.app
ditto Agent.app "$AGENT_TEST_MAC_APP"

cd "$workspace"
export AGENT_GALLERY_DIR='/Volumes/My Shared Files/output'
'/Volumes/My Shared Files/input/gallery-tests' ::screen_gallery::runners::macos:: --test-threads=1 --nocapture
