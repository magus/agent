#!/bin/bash
# Build while Tart starts. Keep DerivedData on the host across disposable runs.
set -euo pipefail
input=$1
mode=$2

build_app() {
    local platform=$1
    local destination=$2
    local log=$3
    python3 tests/ui/vm/build_test_app.py "$platform" "$input/$destination" > "$input/../$log" 2>&1
    echo "$platform app ready in ${SECONDS}s"
}

build_mac() {
    local derived=.build/xctest-macos
    local products="$derived/Build/Products"
    local sdk

    if [[ $mode != prepare ]]; then
        build_app macos Agent.app build-mac.log
    fi

    xcodebuild -quiet -project tests/ui/UITests.xcodeproj -scheme macos \
        -destination platform=macOS,arch=arm64 -derivedDataPath "$derived" \
        -jobs 2 build-for-testing

    ditto "$products/Debug/macos-Runner.app" "$input/Debug/macos-Runner.app"
    sdk=$(xcrun --sdk macosx --show-sdk-version)
    cp "$products/macos_macosx$sdk-arm64.xctestrun" "$input/macos.xctestrun"
    echo "Mac XCTest bundle ready in ${SECONDS}s"
}

build_iphone() {
    local derived=.build/UITests
    local products="$derived/Build/Products"
    local sdk

    if [[ $mode != prepare ]]; then
        build_app simulator Simulator/Agent.app build-simulator.log
    fi

    xcodebuild -quiet -project tests/ui/UITests.xcodeproj -scheme iphone \
        -destination 'generic/platform=iOS Simulator' -derivedDataPath "$derived" \
        -jobs 2 build-for-testing

    ditto "$products/Debug-iphonesimulator/iphone-Runner.app" \
        "$input/Debug-iphonesimulator/iphone-Runner.app"
    sdk=$(xcrun --sdk iphonesimulator --show-sdk-version)
    cp "$products/iphone_iphonesimulator$sdk-arm64-x86_64.xctestrun" "$input/iphone.xctestrun"
    echo "iPhone XCTest bundle ready in ${SECONDS}s"
}

case "$mode" in
    mac-update)
        export CARGO_TARGET_DIR="$PWD/.build/cargo"
        cargo build --locked -p deploy
        cp "$CARGO_TARGET_DIR/debug/deploy" "$input/"
        cargo test --locked -p deploy --no-run --message-format=json > "$input/../build.json"
        binary=$(jq -er 'select(.profile.test and .executable) | .executable' "$input/../build.json")
        cp "$binary" "$input/deploy-tests"
        "$binary"
        build_app mac-update . build-mac.log
        exit
        ;;
    mac) build_mac ;;
    iphone) build_iphone ;;
    gallery|prepare)
        build_iphone &
        iphone_pid=$!
        trap 'wait "$iphone_pid" 2>/dev/null || true' EXIT
        build_mac
        wait "$iphone_pid"
        trap - EXIT
        ;;
    *) exit 2 ;;
esac

if [[ $mode != iphone ]]; then
    swiftc tests/ui/vm/vm_require_desktop.swift -o "$input/vm_require_desktop"
fi

xcodebuild -version > "$input/xcode-version"

# Preparation lists the tests once without installing or running Agent.
if [[ $mode == prepare ]]; then exit; fi

cp tests/ui/vm/vm.sh "$input/"
ditto tests/ui/screen_gallery/screens "$input/tests/ui/screen_gallery/screens"

if [[ $mode != iphone ]]; then
    mkdir -p "$input/tests/apple/mac" "$input/tests/ui/screen_gallery/core/capture"
    cp tests/apple/mac/loopback.sb "$input/tests/apple/mac/"
    cp tests/ui/screen_gallery/core/capture/macos.plist "$input/tests/ui/screen_gallery/core/capture/"
    swiftc tests/apple/mac/prepare_window.swift -o "$input/prepare_window"
fi

swiftc -O tests/ui/screen_gallery/core/compare/compare.swift -o "$input/compare"
echo "Gallery tools ready in ${SECONDS}s"
