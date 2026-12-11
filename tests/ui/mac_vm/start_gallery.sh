#!/bin/bash
set -euo pipefail

input=$(cd "$1" && pwd)
output=$(cd "$2" && pwd)
name=agent-mac-gallery

mkdir -p "$input/tests/apple/mac" "$input/tests/ui/mac_vm" "$input/tests/ui/screen_gallery"
ditto .build/native/macos/Agent.app "$input/Agent.app"
cp tests/apple/mac/{loopback.sb,ui_driver.swift} "$input/tests/apple/mac/"
cp tests/ui/mac_vm/{require_guest_desktop.swift,run_gallery.sh} "$input/tests/ui/mac_vm/"
for tree in core screens; do
    ditto "tests/ui/screen_gallery/$tree" "$input/tests/ui/screen_gallery/$tree"
done

boot_start=$SECONDS
echo "Gallery inputs ready in ${SECONDS}s"

# Only the gallery files cross into the guest. It can write to the capture directory.
tart run "$name" --no-graphics --no-audio --no-usb-accessories --no-clipboard --net-host \
    --dir="input:$input:ro" --dir="output:$output" &
vm_pid=$!

cleanup() {
    local stop_start=$SECONDS
    if kill -0 "$vm_pid" 2>/dev/null; then
        kill -TERM "$vm_pid" 2>/dev/null || true
    fi
    wait "$vm_pid" 2>/dev/null || true
    echo "VM stopped in $((SECONDS-stop_start))s"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

deadline=$((SECONDS + 180))
while (( SECONDS < deadline )); do
    if ! kill -0 "$vm_pid" 2>/dev/null; then
        echo "Tart exited before the guest was ready." >&2
        exit 1
    fi
    # An unresponsive guest agent can leave tart exec waiting through the entire boot.
    remaining=$((deadline - SECONDS))
    if { /usr/bin/perl -e 'alarm shift; exec @ARGV' "$remaining" \
        tart exec "$name" /bin/test -r '/Volumes/My Shared Files/input/gallery-tests'; } 2>/dev/null; then
        echo "VM ready in $((SECONDS-boot_start))s"
        tart exec "$name" /usr/bin/env "AGENT_GALLERY_SOURCE_FINGERPRINT=$AGENT_GALLERY_SOURCE_FINGERPRINT" /bin/bash '/Volumes/My Shared Files/input/tests/ui/mac_vm/run_gallery.sh'
        exit $?
    fi
    sleep 2
done
echo "The guest did not mount the gallery inputs before the timeout." >&2
exit 1
