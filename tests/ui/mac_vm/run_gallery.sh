#!/bin/bash
# Run inside the VM. Copy the app to the guest disk before launching it.
set -euo pipefail
cd '/Volumes/My Shared Files/input'

defaults write com.apple.Accessibility PrefersNonBlinkingCursorIndicator -bool YES

workspace=$(mktemp -d)
trap 'rm -rf "$workspace"' EXIT
ditto Agent.app "$workspace/Agent.app"
export AGENT_TEST_MAC_APP="$workspace/Agent.app"
export AGENT_GALLERY_DIR='/Volumes/My Shared Files/output'
./gallery-tests ::screen_gallery::macos:: --test-threads=1 --nocapture
