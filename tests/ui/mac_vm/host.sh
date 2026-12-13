#!/bin/bash
set -euo pipefail

input=$(cd "$1" && pwd)
output=$(cd "$2" && pwd)
name=agent-mac-test-run
owner="${AGENT_TEST_DIR:?}/$name.mac"

# The suite lock covers both recovery and the new run.
recover_vm() {
    local inventory config address
    inventory=$(tart list --format json)
    if ! jq -e --arg name "$name" 'any(.[]; .Source == "local" and .Name == $name)' <<< "$inventory" >/dev/null; then
        rm -f "$owner"
        return
    fi

    config=$(tart get "$name" --format json)
    address=$(jq -er '.MACAddress' <<< "$config")
    if [[ ! -s "$owner" || "$address" != "$(cat "$owner")" ]]; then
        echo "Cannot verify ownership of $name. Leaving it untouched." >&2
        exit 1
    fi

    if jq -e '.Running' <<< "$config" >/dev/null; then
        tart stop "$name"
    fi
    tart delete "$name"
    rm -f "$owner"
}

recover_vm

mkdir -p "$input/tests/apple/mac" "$input/tests/ui/mac_vm" "$input/tests/ui/screen_gallery"
ditto .build/native/macos/Agent.app "$input/Agent.app"
cp tests/apple/mac/loopback.sb "$input/tests/apple/mac/"
cp tests/ui/mac_vm/{require_guest_desktop.swift,prepare_window.swift,guest.sh} "$input/tests/ui/mac_vm/"
ditto tests/ui/UITests.xcodeproj "$input/tests/ui/UITests.xcodeproj"
for tree in core screens macos; do
    ditto "tests/ui/screen_gallery/$tree" "$input/tests/ui/screen_gallery/$tree"
done

vm_pid=""
cleanup() {
    local stop_start=$SECONDS
    if [[ -n "$vm_pid" ]] && kill -0 "$vm_pid" 2>/dev/null; then
        kill -TERM "$vm_pid" 2>/dev/null || true
    fi
    if [[ -n "$vm_pid" ]]; then wait "$vm_pid" 2>/dev/null || true; fi
    recover_vm
    echo "VM stopped in $((SECONDS-stop_start))s"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

tart clone agent-mac-xctest "$name"
tart get "$name" --format json | jq -er '.MACAddress' > "$owner.tmp"
mv "$owner.tmp" "$owner"
boot_start=$SECONDS
echo "Gallery inputs ready in ${SECONDS}s"

# Only the gallery files cross into the guest. It can write to the capture directory.
tart run "$name" --no-graphics --no-audio --no-usb-accessories --no-clipboard --net-host \
    --dir="input:$input:ro" --dir="output:$output" &
vm_pid=$!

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
        status=0
        tart exec "$name" /usr/bin/env \
            "AGENT_GALLERY_SOURCE_FINGERPRINT=$AGENT_GALLERY_SOURCE_FINGERPRINT" \
            /bin/bash '/Volumes/My Shared Files/input/tests/ui/mac_vm/guest.sh' || status=$?

        if [[ ! -s "$output/report.json" ]]; then
            echo "The guest did not write a Mac gallery report to $output." >&2
            exit 1
        fi
        exit "$status"
    fi
    sleep 2
done
echo "The guest did not mount the gallery inputs before the timeout." >&2
exit 1
