#!/bin/bash
set -euo pipefail

vm_dir=$(cd "$(dirname "$0")" && pwd)
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
cd "$root"
mkdir -p input output .build/tests
receipt=.build/tests/agent-mac-test-run.mac

expect_failure() {
    set +e
    # shellcheck source=tests/ui/vm/host.sh
    (source "$vm_dir/host.sh" input output "$1") > log 2>&1
    local status=$?
    set -e
    test "$status" = 1
}

# Exercise the real recovery path without contacting Tart or touching any host VM.
tart() {
    case "$*" in
        'list --format json') echo '[{"Name":"agent-mac-test-run","Source":"local"}]' ;;
        'get agent-mac-test-run --format json') echo '{"MACAddress":"owned","Running":true}' ;;
        'stop agent-mac-test-run') echo stopped >> actions ;;
        'delete agent-mac-test-run') echo deleted >> actions ;;
        'get agent-gallery-ready --format json') echo '{"State":"stopped"}' ;;
        *) echo "unexpected tart $*" >> actions; return 1 ;;
    esac
}

for mode in mac iphone gallery; do
    for sample in missing different owned; do
        : > actions
        if [[ $sample != missing ]]; then echo "$sample" > "$receipt"; fi

        # Even a recovered run must stop when the combined image is unavailable.
        expect_failure "$mode"
        if [[ $sample == owned ]]; then
            grep -q 'tests/run.sh prepare' log
            test "$(cat actions)" = $'stopped\ndeleted'
            test ! -e "$receipt"
        else
            grep -q 'Cannot verify ownership' log
            test ! -s actions
        fi
    done
done

# Preparation must reject an unsuitable base before it tries to clone it.
mkdir -p tests/ui/vm
: > tests/ui/vm/host_vm_prepare.sh
tart() {
    case "$*" in
        'list --format json') echo '[]' ;;
        'get agent-gallery-ready') [[ $sample == existing ]] ;;
        'get macos-tahoe-base --format json') printf '{"State":"%s"}\n' "$sample" ;;
        'get agent-gallery-ready --format json') echo '{"State":"suspended"}' ;;
        'clone agent-gallery-ready agent-mac-test-run') ;;
        'get agent-mac-test-run --format json') echo '{"MACAddress":"owned"}' ;;
        # Stand in for the Tart process until cleanup stops it.
        'run agent-mac-test-run '*) exec sleep 10 ;;
        'stop agent-mac-test-run '*) echo requested >> actions; return 1 ;;
        *) echo "$*" >> actions; return 1 ;;
    esac
}

for sample in existing running suspended stopped; do
    : > actions
    expect_failure prepare
    case "$sample" in
        existing) grep -q 'agent-gallery-ready already exists' log ;;
        running|suspended) grep -q 'Expected a stopped macos-tahoe-base' log ;;
        stopped) test "$(cat actions)" = 'clone macos-tahoe-base agent-mac-test-run'; continue ;;
    esac
    test ! -s actions
done

# A failed build must ask Tart to release the network before falling back to SIGTERM.
echo 'exit 1' > tests/ui/vm/host_build_tests.sh
: > actions
expect_failure mac
test "$(cat actions)" = requested

# Stop before staging files if the host has not approved and set up Xcode.
mkdir -p tests/apple/iphone Xcode.app/Contents/MacOS
cp "$vm_dir/../../apple/iphone/device.json" tests/apple/iphone/
ln -s /usr/bin/true Xcode.app/Contents/MacOS/Xcode

xcode-select() {
    echo "$root/Xcode.app/Contents/Developer"
}

xcodebuild() {
    echo "$*" >> actions
    [[ $* != "$rejected_check" ]]
}

xcrun() {
    echo runtime >> actions
    jq '[{runtimeIdentifier: .runtime, state: "Ready", signatureState: "Verified", path: "test.dmg"}]' \
        tests/apple/iphone/device.json
}

for rejected_check in "-license check" "-checkFirstLaunchStatus"; do
    : > actions
    set +e
    # shellcheck source=tests/ui/vm/host_vm_prepare.sh
    (source "$vm_dir/host_vm_prepare.sh" input) > log 2>&1
    status=$?
    set -e

    test "$status" = 1
    test "$(tail -1 actions)" = "$rejected_check"
    test ! -e input/Xcode.aar
done

# The VM needs the developer tools but no App Store receipt.
rejected_check=
mkdir Xcode.app/Contents/_MASReceipt
: > Xcode.app/Contents/_MASReceipt/receipt
: > test.dmg
cp "$vm_dir/vm_prepare.sh" tests/ui/vm/

# shellcheck source=tests/ui/vm/host_vm_prepare.sh
(source "$vm_dir/host_vm_prepare.sh" input) > log
aa list -i input/Xcode.aar > files
grep -q 'Contents/MacOS/Xcode' files
if grep -q '_MASReceipt' files; then
    echo "The VM archive includes the host's Xcode receipt." >&2
    exit 1
fi
