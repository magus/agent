#!/bin/bash
# Run once when creating the snapshot. Ordinary tests start in vm.sh.
set -euo pipefail
[[ $(sysctl -n hw.model) == VirtualMac* ]]
cd '/Volumes/My Shared Files/input'

name=$(plutil -extract name raw device.json)
clone_name_prefix=$(plutil -extract clone_name_prefix raw device.json)
runtime=$(plutil -extract runtime raw device.json)
model=$(plutil -extract model raw device.json)
simulator_count=$(plutil -extract simulator_count raw device.json)
if [[ ! $simulator_count =~ ^[1-9][0-9]*$ ]]; then
    echo "Expected a positive simulator_count in device.json." >&2
    exit 1
fi

directory="$HOME/gallery-phones"
mkdir -m 700 "$directory"

# Do the first display mode switch here. Each test still verifies the restored display.
defaults write com.apple.Accessibility PrefersNonBlinkingCursorIndicator -bool YES
./vm_require_desktop

xcrun simctl runtime add Restore/*.dmg
xcrun simctl list runtimes | grep -F "$runtime"

# A simulator booted too early keeps loading separate copies of the system libraries.
xcrun simctl runtime dyld_shared_cache update "$runtime"

existing=$(xcrun simctl list devices)
if grep -F "$name" <<< "$existing"; then
    echo "Expected a clean Mac template without test devices." >&2
    exit 1
fi

template=$(xcrun simctl create "$name" "$model" "$runtime")
xcrun simctl bootstatus "$template" -b
xcrun simctl shutdown "$template"

for ((slot = 1; slot <= simulator_count; slot++)); do
    id=$(xcrun simctl clone "$template" "$clone_name_prefix $slot")
    echo "$id" > "$directory/$slot"
    xcrun simctl bootstatus "$id" -b
done

# Start XCTest and verify both destinations without running any cases.
workspace=$(mktemp -d)
ditto Debug "$workspace/Debug"
ditto Debug-iphonesimulator "$workspace/Debug-iphonesimulator"
cp macos.xctestrun iphone.xctestrun "$workspace"
cd "$workspace"

list_tests() {
    local scheme=$1
    local destination=$2
    local output="$scheme-$destination.txt"
    xcodebuild -quiet test-without-building -xctestrun "$scheme.xctestrun" \
        -destination "$destination" -parallel-testing-enabled NO -enumerate-tests \
        -test-enumeration-style flat -test-enumeration-output-path "$output"
    test -s "$output"
}

list_tests macos platform=macOS,arch=arm64
for ((slot = 1; slot <= simulator_count; slot++)); do
    id=$(cat "$directory/$slot")
    list_tests iphone "id=$id"
    xcrun simctl uninstall "$id" com.iamnoah.agent.layout-tests.xctrunner
done
cd "$HOME"
rm -rf "$workspace"

# Boot status does not cover indexing or wallpaper setup. Let them finish once.
quiet=0
while (( SECONDS < 600 )); do
    sleep 5
    if ps -A -o %cpu= | awk '{ total += $1 } END { exit (total >= 100) }'; then
        quiet=$((quiet + 1))
        if (( quiet == 4 )); then
            echo "Prepared clean simulators in ${SECONDS}s."
            exit
        fi
    else
        quiet=0
    fi
done
echo "The VM did not idle after simulator startup." >&2
exit 1
