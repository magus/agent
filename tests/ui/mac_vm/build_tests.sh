#!/bin/bash
# Build while Tart starts. Keep DerivedData on the host across disposable runs.
set -euo pipefail
input=$1
derived=.build/xctest-macos
products="$derived/Build/Products"

mkdir -p "$input/tests/apple/mac" "$input/tests/ui/mac_vm" "$input/tests/ui/screen_gallery/core/capture"
ditto .build/native/macos/Agent.app "$input/Agent.app"
cp tests/apple/mac/loopback.sb "$input/tests/apple/mac/"
cp tests/ui/mac_vm/guest.sh "$input/tests/ui/mac_vm/"
cp tests/ui/screen_gallery/core/capture/macos.plist "$input/tests/ui/screen_gallery/core/capture/"
ditto tests/ui/screen_gallery/screens "$input/tests/ui/screen_gallery/screens"

xcodebuild -quiet -project tests/ui/UITests.xcodeproj -scheme macos \
    -destination platform=macOS,arch=arm64 -derivedDataPath "$derived" \
    -jobs 2 build-for-testing
echo "Mac XCTest bundle ready in ${SECONDS}s"

mkdir -p "$input/Debug"
ditto "$products/Debug/macos-Runner.app" "$input/Debug/macos-Runner.app"
sdk=$(xcrun --sdk macosx --show-sdk-version)
cp "$products/macos_macosx$sdk-arm64.xctestrun" "$input/macos.xctestrun"
xcodebuild -version > "$input/xcode-version"
swiftc tests/ui/mac_vm/prepare_window.swift -o "$input/prepare_window"
swiftc tests/ui/mac_vm/require_guest_desktop.swift -o "$input/require_guest_desktop"
swiftc -O tests/ui/screen_gallery/core/compare/compare.swift -o "$input/compare"
echo "Mac gallery tools ready in ${SECONDS}s"
