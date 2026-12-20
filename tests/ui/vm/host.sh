#!/bin/bash
set -euo pipefail

input=$(cd "$1" && pwd)
output=$(cd "$2" && pwd)
name=agent-mac-test-run
owner=".build/tests/$name.mac"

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

snapshot=agent-gallery-ready
mode=$3
if [[ $mode == prepare ]]; then
    template=macos-tahoe-base
    if tart get "$snapshot" >/dev/null 2>&1; then
        echo "$snapshot already exists. See docs/tests/tests.md to refresh it." >&2
        exit 1
    fi
    if ! tart get "$template" --format json | jq -e '.State == "stopped"' >/dev/null; then
        echo "Expected a stopped $template. See docs/tests/tests.md." >&2
        exit 1
    fi
    /bin/bash tests/ui/vm/host_vm_prepare.sh "$input"
else
    template=$snapshot
    if ! tart get "$snapshot" --format json | jq -e '.State == "suspended"' >/dev/null; then
        echo "Expected a suspended $snapshot. Run tests/run.sh prepare. See docs/tests/tests.md." >&2
        exit 1
    fi
fi

vm_pid=""
cleanup() {
    local stop_start=$SECONDS
    if [[ -n "$vm_pid" ]] && kill -0 "$vm_pid" 2>/dev/null; then
        # A normal Tart stop releases the host-only network before the clone is deleted.
        tart stop "$name" --timeout 5 || kill -TERM "$vm_pid" 2>/dev/null || true
    fi
    if [[ -n "$vm_pid" ]]; then wait "$vm_pid" 2>/dev/null || true; fi
    recover_vm
    echo "VM stopped in $((SECONDS-stop_start))s"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

clone_start=$SECONDS
tart clone "$template" "$name"
tart get "$name" --format json | jq -er '.MACAddress' > "$owner.tmp"
mv "$owner.tmp" "$owner"
if [[ $mode == prepare ]]; then
    tart set "$name" --cpu 8 --memory 16384 --display 1440x900pt
    disk=$(tart get "$name" --format json | jq -er '.Disk')
    if (( disk < 86 )); then
        tart set "$name" --disk-size 86
    fi
fi
echo "Cloned $template in $((SECONDS-clone_start))s"

start_vm() {
    boot_start=$SECONDS
    tart run "$name" --suspendable --no-graphics --no-audio --no-usb-accessories --no-clipboard --net-host \
        --dir="input:$input:ro" --dir="output:$output" &
    vm_pid=$!
}

wait_for_vm() {
    local remaining
    local probe="/Volumes/My Shared Files/input/$1"
    local deadline=$((SECONDS + 180))
    while (( SECONDS < deadline )); do
        if ! kill -0 "$vm_pid" 2>/dev/null; then
            echo "Tart exited before the VM was ready." >&2
            exit 1
        fi
        # An early connection can keep waiting after the VM starts answering new ones.
        # Bound only the readiness check. Keep the full boot deadline.
        remaining=$((deadline - SECONDS))
        if (( remaining <= 0 )); then break; fi
        if (( remaining > 2 )); then remaining=2; fi
        if { /usr/bin/perl -e 'alarm shift; exec @ARGV' "$remaining" \
            tart exec "$name" /bin/test -r "$probe"; } 2>/dev/null; then
            echo "VM ready in $((SECONDS-boot_start))s"
            return
        fi
        sleep 0.2
    done
    echo "The VM did not mount the gallery inputs before the timeout." >&2
    exit 1
}

start_vm
/usr/bin/nice -n 10 /bin/bash tests/ui/vm/host_build_tests.sh "$input" "$mode"

if [[ $mode == prepare ]]; then
    prepare='/Volumes/My Shared Files/input/vm_prepare.sh'
    wait_for_vm vm_prepare.sh
    /usr/bin/perl -e 'alarm 600; exec @ARGV' tart exec "$name" /bin/bash "$prepare" install

    # The new login session picks up Dark appearance and the installed Xcode services.
    tart stop "$name" --timeout 60
    wait "$vm_pid"
    start_vm
    wait_for_vm vm_prepare.sh
elif [[ $mode == mac-update ]]; then
    wait_for_vm deploy-tests
    # Stop the clone's idle iPhone simulators before advancing its clock.
    /usr/bin/perl -e 'alarm 60; exec @ARGV' tart exec "$name" /usr/bin/xcrun simctl shutdown all
else
    wait_for_vm vm.sh
fi

# A suspended VM resumes at the time of the snapshot.
tart exec "$name" /usr/bin/sudo -n /bin/date -u "$(date -u +%m%d%H%M%Y.%S)"
if [[ $mode == prepare ]]; then
    /usr/bin/perl -e 'alarm 900; exec @ARGV' tart exec "$name" /bin/bash "$prepare" simulators
    tart suspend "$name"
    wait "$vm_pid"
    vm_pid=""
    tart rename "$name" "$snapshot"
    echo "Prepared $snapshot"
    exit
fi

if [[ $mode == mac-update ]]; then
    test_name=deploy_test::install_and_restore
    "$input/deploy-tests" --ignored --exact "$test_name" --list | grep -Fx "$test_name: test"
    # Nine launches can use 270 seconds before counting signing checks and transfers.
    /usr/bin/perl -e 'alarm 600; exec @ARGV' tart exec "$name" \
        '/Volumes/My Shared Files/input/deploy-tests' --ignored --exact "$test_name" --nocapture \
        2>&1 | tee "$output/mac-update.log"
    grep -q 'test result: ok. 1 passed;' "$output/mac-update.log"
    exit
fi

tart exec "$name" /usr/bin/env \
    "AGENT_GALLERY_SCENARIO=${AGENT_GALLERY_SCENARIO:-}" \
    "AGENT_GALLERY_SOURCE_FINGERPRINT=$AGENT_GALLERY_SOURCE_FINGERPRINT" \
    /bin/bash '/Volumes/My Shared Files/input/vm.sh'
