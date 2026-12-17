#!/bin/bash
# The host restarts this VM between installation and simulator setup.
set -euo pipefail

if [[ $(sysctl -n hw.model) != VirtualMac* ]]; then
    echo "Run tests/run.sh prepare on the host." >&2
    exit 1
fi

cd '/Volumes/My Shared Files/input'

if [[ $1 == install ]]; then
    defaults write -g AppleInterfaceStyleSwitchesAutomatically -bool NO
    defaults write -g AppleInterfaceStyle -string Dark
    defaults write com.apple.Accessibility PrefersNonBlinkingCursorIndicator -bool YES

    echo "Installing Xcode in the VM"
    sudo -n mkdir /Applications/Xcode.app
    sudo -n aa extract -i Xcode.aar -d /Applications/Xcode.app -t 4
    sudo -n xcode-select --switch /Applications/Xcode.app/Contents/Developer

    echo "Running first launch for the host's licensed Xcode in the VM"
    sudo -n xcodebuild -license accept
    sudo -n xcodebuild -runFirstLaunch
    echo "Installed Xcode in ${SECONDS}s"
    exit
fi

if [[ $1 != simulators ]]; then
    echo "Unknown VM preparation step: $1" >&2
    exit 1
fi

xcodebuild -checkFirstLaunchStatus
xcodebuild -version | diff -u xcode-version -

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

xcrun simctl runtime add Restore/*.dmg
xcrun simctl list runtimes | grep -F "$runtime"

# A simulator booted too early keeps loading separate copies of the system libraries.
xcrun simctl runtime dyld_shared_cache update "$runtime"

existing=$(xcrun simctl list devices)
if grep -F "$name" <<< "$existing"; then
    echo "Expected a clean Tahoe base without test devices." >&2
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

./vm_require_desktop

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
    echo "Listing $scheme tests on $destination"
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

# Leave the shared folder idle so the resumed VM sees the next run's inputs.
cd "$HOME"
rm -rf "$workspace"

# Boot status does not cover indexing or wallpaper setup. Let them finish once.
echo "Waiting for the VM to idle"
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
