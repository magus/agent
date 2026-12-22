#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
repo=$PWD
vm="$repo/tests/ui/vm"
queue="$repo/.build/tests"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}
export RUST_TEST_THREADS=${RUST_TEST_THREADS:-2}

non_ui_command=(
    /usr/bin/nice -n 10 cargo test --workspace --no-fail-fast --
    --skip ::screen_gallery::runners::macos:: --skip ::screen_gallery::runners::iphone::
)
if [[ ${1:-} == non-ui && $# == 1 ]]; then
    exec "${non_ui_command[@]}"
fi

# The monitor starts this script again in a separate process group. It can then
# stop the whole suite if the desktop stalls. --monitored prevents another restart.
if [[ ${1:-} != --monitored ]]; then
    exec python3 "$repo/tests/core/monitor_host.py" /bin/bash "$repo/tests/run.sh" --monitored "$@"
fi
shift

mode=${1:-1}
if (( $# > 1 )); then
    if [[ $# != 2 || -z $2 || ( $mode != mac && $mode != iphone ) ]]; then
        echo "Usage: tests/run.sh mac|iphone [scenario]" >&2
        exit 2
    fi
fi
export AGENT_GALLERY_SCENARIO=${2:-}
case "$mode" in
    1|4) count=$mode ;;
    mac|iphone|gallery|prepare|mac-update) count=1 ;;
    *) echo "Usage: tests/run.sh [1|4|mac|iphone|gallery|prepare|mac-update|non-ui]" >&2; exit 2 ;;
esac
(umask 077 && mkdir -p "$queue")
if ! /usr/bin/shlock -p $$ -f "$queue/suite.lock"; then
    echo "Another suite is running." >&2
    exit 1
fi
batch=""

cleanup() {
    local status=$?
    if [[ -n "$batch" ]]; then
        rm -rf "$batch/input"
    fi
    rm -f "$queue/suite.lock"
    exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
mkdir -p "$repo/.scratch"
base="$repo/.scratch/$(date +%Y-%m-%d-%H-%M)-tests"
candidate=$base
number=1
while [[ -e "$candidate" || -L "$candidate" ]]; do
    number=$((number + 1))
    printf -v candidate '%s-%03d' "$base" "$number"
done
mkdir -m 700 "$candidate"
batch=$candidate
echo "Suite logs: $batch"
mkdir "$batch/input"
if [[ $mode == prepare || $mode == mac-update ]]; then
    mkdir "$batch/output"
    "$vm/host.sh" "$batch/input" "$batch/output" "$mode"
    exit
fi

gallery_fingerprint=$(python3 tests/ui/screen_gallery/gallery.py source-id)
export AGENT_GALLERY_SOURCE_FINGERPRINT="$gallery_fingerprint"

# Both platforms use the same Rust runner. Build it before the background workspace
# tests take Cargo's build lock.
build_start=$SECONDS
/usr/bin/nice -n 10 cargo test --lib --no-run --message-format=json > "$batch/build.json"
test_binary=$(jq -er '
    select(.target.name == "agent_client" and .profile.test and .executable) | .executable
' "$batch/build.json")
cp "$test_binary" "$batch/input/gallery-tests"
echo "Gallery runner build: $((SECONDS-build_start))s"

run_vm() {
    local platforms=$1
    local result=0
    local capture="$out/captured"
    local item

    # Only this folder is writable from the VM. Keep host logs outside it.
    mkdir "$capture" || return 1
    "$vm/host.sh" "$batch/input" "$capture" "$platforms" || result=$?
    for item in "$capture"/*; do
        [[ -e "$item" ]] || continue
        mv "$item" "$out/" || return 1
    done
    rmdir "$capture" || return 1
    return "$result"
}

time_group() (
    SECONDS=0
    trap 'echo "Group elapsed: ${SECONDS}s"' EXIT
    "$@"
)

for ((run=1; run<=count; run++)); do
    start=$SECONDS
    out="$batch/run-$run"
    mkdir "$out"
    if [[ $mode == mac || $mode == iphone ]]; then
        status=0
        time_group run_vm "$mode" || status=$?
        if [[ -s "$out/$mode.log" ]]; then cat "$out/$mode.log"; fi
        if [[ ! -s "$out/$mode/report.json" || ! -s "$out/$mode.log" ]]; then
            echo "Missing $mode gallery report or log in $out." >&2
            exit 1
        fi
        exit "$status"
    fi

    status=0
    time_group run_vm gallery > "$out/vm.log" 2>&1 &
    worker_list=($!)
    group_list=(vm mac iphone)
    if [[ $mode != gallery ]]; then
        echo "Run $run/$count. Local output: $out/local.log"
        time_group /usr/sbin/taskpolicy -b "${non_ui_command[@]}" > "$out/local.log" 2>&1 &
        worker_list+=($!)
        group_list+=(local)
    fi

    for pid in "${worker_list[@]}"; do
        wait "$pid" || status=1
    done

    for group in "${group_list[@]}"; do
        if [[ ! -s "$out/$group.log" ]]; then
            echo "Missing $group log." >&2
            status=1
            continue
        fi
        echo "$group group: $(awk '/^Group elapsed: / { print $3 }' "$out/$group.log")"
        grep -E '^(test result:|warning: host_xcode=)' "$out/$group.log" || true
        if (( status )); then tail -15 "$out/$group.log"; fi
    done
    if [[ ! -s "$out/mac/report.json" || ! -s "$out/iphone/report.json" ]]; then
        echo "The suite is missing a platform gallery report." >&2
        status=1
    fi
    if (( run == count || status )) && [[ -s "$out/mac/report.json" || -s "$out/iphone/report.json" ]]; then
        publish_start=$SECONDS
        python3 tests/ui/screen_gallery/gallery.py publish "$out/mac" "$out/iphone"
        echo "Gallery publication: $((SECONDS-publish_start))s"
    fi
    rm -rf "$out/mac" "$out/iphone"
    echo "Run $run: $((SECONDS-start))s; elapsed including setup: ${SECONDS}s"
    if (( status )); then exit "$status"; fi
done

if [[ $mode == gallery ]]; then exit 0; fi

install_start=$SECONDS
python3 packaging/apple/install_review_apps.py

# Compare the copy launched in each VM with the verified MacBook executable.
mac_hash=$(shasum -a 256 .build/native/macos/development/Agent.app/Contents/MacOS/AgentApp | cut -d ' ' -f 1)
for ((run=1; run<=count; run++)); do
    if [[ $(<"$batch/run-$run/mac.sha256") != "$mac_hash" ]]; then
        echo "The Mac executable in run $run differs from the MacBook review app." >&2
        exit 1
    fi
done
echo "Mac executable matched in all runs: $mac_hash"
echo "App verification: $((SECONDS-install_start))s; full suite: ${SECONDS}s"
