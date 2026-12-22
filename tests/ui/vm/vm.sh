#!/bin/bash
# The VM disk and XCTest containers belong to this run's disposable clone.
set -euo pipefail
input='/Volumes/My Shared Files/input'
output='/Volumes/My Shared Files/output'
cd "$input"

host_xcode=$(paste -sd ' ' xcode-version)
vm_xcode=$(xcodebuild -version | paste -sd ' ' -)
if [[ $host_xcode != "$vm_xcode" ]]; then
    echo "warning: host_xcode='$host_xcode' vm_xcode='$vm_xcode'" >&2
fi

workspace=$(mktemp -d)
ditto tests "$workspace/tests"
cp compare "$workspace/"

run_platform() (
    start=$SECONDS
    trap 'echo "Group elapsed: $((SECONDS-$start))s"' EXIT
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

    run_platform macos mac > "$output/mac.log" 2>&1 &
    mac_pid=$!
fi

status=0
if [[ -f iphone.xctestrun ]]; then
    ditto Debug-iphonesimulator "$workspace/Debug-iphonesimulator"
    cp iphone.xctestrun "$workspace/"
    export AGENT_TEST_SIMULATOR_APP="$workspace/Simulator/Agent.app"
    ditto Simulator/Agent.app "$AGENT_TEST_SIMULATOR_APP"

    # Simulator installs can stall the first Mac frame past Welcome's deadline.
    # If Mac startup fails, continue after prepare_window's timeout.
    if [[ -n ${mac_pid:-} ]]; then
        deadline=$((SECONDS + 15))
        while [[ ! -f "$workspace/mac-window-ready" ]] && (( SECONDS < deadline )); do
            kill -0 "$mac_pid" 2>/dev/null || break
            sleep 0.1
        done
    fi

    run_platform iphone iphone > "$output/iphone.log" 2>&1 || status=$?
    if [[ -d "$workspace/diagnostics" ]]; then
        ditto "$workspace/diagnostics" "$output/diagnostics/iphone"
    fi
fi

if [[ -n ${mac_pid:-} ]]; then
    wait "$mac_pid" || status=$?
fi
exit "$status"
