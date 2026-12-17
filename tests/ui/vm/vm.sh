#!/bin/bash
# The VM disk and XCTest containers belong to this run's disposable clone.
set -euo pipefail
input='/Volumes/My Shared Files/input'
output='/Volumes/My Shared Files/output'
cd "$input"
xcodebuild -version | diff -u xcode-version -

workspace=$(mktemp -d)
ditto tests "$workspace/tests"
cp compare "$workspace/"

run_platform() (
    SECONDS=0
    trap 'echo "Group elapsed: ${SECONDS}s"' EXIT
    cd "$workspace" || exit 1
    export AGENT_GALLERY_DIR="$output/$2"
    mkdir "$AGENT_GALLERY_DIR" || exit 1
    "$input/gallery-tests" "::screen_gallery::runners::$1::" --test-threads=1 --nocapture
)

if [[ -f macos.xctestrun ]]; then
    defaults write com.apple.Accessibility PrefersNonBlinkingCursorIndicator -bool YES
    ditto Debug "$workspace/Debug"
    cp macos.xctestrun prepare_window vm_require_desktop "$workspace/"
    export AGENT_TEST_MAC_APP=/private/tmp/Agent.app
    ditto Agent.app "$AGENT_TEST_MAC_APP"
    shasum -a 256 "$AGENT_TEST_MAC_APP/Contents/MacOS/AgentApp" | cut -d ' ' -f 1 > "$output/mac.sha256"
fi

if [[ -f iphone.xctestrun ]]; then
    ditto Debug-iphonesimulator "$workspace/Debug-iphonesimulator"
    cp iphone.xctestrun "$workspace/"
    export AGENT_TEST_SIMULATOR_APP="$workspace/Simulator/Agent.app"
    ditto Simulator/Agent.app "$AGENT_TEST_SIMULATOR_APP"

    run_platform iphone iphone > "$output/iphone.log" 2>&1 &
    iphone_pid=$!
fi

status=0
if [[ -f macos.xctestrun ]]; then
    run_platform macos mac > "$output/mac.log" 2>&1 || status=$?
fi

if [[ -n ${iphone_pid:-} ]]; then
    wait "$iphone_pid" || status=$?
    if [[ -d "$workspace/diagnostics" ]]; then
        ditto "$workspace/diagnostics" "$output/diagnostics/iphone"
    fi
fi
exit "$status"
