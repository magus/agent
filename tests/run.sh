#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
repo=$PWD
vm="$repo/tests/ui/mac_vm"
queue="$repo/.build/test-suite"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}
export RUST_TEST_THREADS=${RUST_TEST_THREADS:-2}

non_ui_command=(
    /usr/bin/nice -n 10 cargo test --workspace --no-fail-fast --
    --skip ::screen_gallery::macos:: --skip ::screen_gallery::iphone::
)
if [[ ${1:-} == non-ui && $# == 1 ]]; then
    exec "${non_ui_command[@]}"
fi

# Monitor one process group containing all builds and test workers.
if [[ ${1:-} != --monitored ]]; then
    exec python3 "$vm/watch_desktop.py" /bin/bash "$repo/tests/run.sh" --monitored "$@"
fi
shift

count=${1:-1}
case "$count" in
    1|4) ;;
    *) echo "Usage: tests/run.sh [1|4|non-ui]" >&2; exit 2 ;;
esac
if ! tart get agent-mac-gallery >/dev/null; then
    echo "Set up the local agent-mac-gallery VM as described in docs/tests/tests.md." >&2
    exit 1
fi

mkdir -p -m 700 "$queue"
if ! /usr/bin/shlock -p $$ -f "$queue/suite.lock"; then
    echo "Another suite is running." >&2
    exit 1
fi
batch=""
cleanup() {
    if [[ -n "$batch" ]]; then
        for registration in "$batch"/simulators/*; do
            [[ -f "$registration" ]] || continue
            id=${registration##*/}
            if [[ "$id" =~ ^[0-9a-fA-F-]{36}$ ]]; then xcrun simctl delete "$id" || true; fi
        done
        rm -rf "$batch/input"
    fi
    rm -f "$queue/suite.lock"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
mkdir -p "$repo/.scratch"
base="$repo/.scratch/$(date +%Y-%m-%d-%H-%M)-test-suite"
candidate=$base
number=1
while [[ -e "$candidate" || -L "$candidate" ]]; do
    number=$((number + 1))
    printf -v candidate '%s-%03d' "$base" "$number"
done
mkdir -m 700 "$candidate"
batch=$candidate
echo "Suite logs: $batch"
mkdir "$batch/simulators"
export AGENT_TEST_SIMULATOR_DIR="$batch/simulators"
export AGENT_TEST_SIMULATOR_APP="$repo/.build/native/simulator/Agent.app"

gallery_fingerprint=$(python3 tests/ui/screen_gallery/gallery.py source-id)
export AGENT_GALLERY_SOURCE_FINGERPRINT="$gallery_fingerprint"

mkdir "$batch/input"

run_mac() {
    if (( run == 1 )); then
        /usr/bin/nice -n 10 python3 packaging/apple/build.py macos > "$batch/build-mac.log" 2>&1
        cargo test --lib --no-run --message-format=json > "$batch/build.json"
        test_binary=$(python3 -c 'import json,sys
for row in map(json.loads, sys.stdin):
    if row.get("target", {}).get("name") == "agent_client" and row.get("executable") and row["profile"]["test"]:
        print(row["executable"])' < "$batch/build.json")
        cp "$test_binary" "$batch/input/gallery-tests"
        echo "Mac build ready after ${SECONDS}s"
    fi
    "$vm/start_gallery.sh" "$batch/input" "$out/mac"
}

run_iphone() {
    if (( run == 1 )); then
        /usr/bin/nice -n 10 python3 packaging/apple/build.py simulator > "$batch/build-simulator.log" 2>&1
    fi
    echo "iPhone app ready after ${SECONDS}s"
    AGENT_GALLERY_DIR="$out/iphone" /usr/bin/nice -n 10 cargo test --lib ::screen_gallery::iphone:: -- --nocapture
}

time_group() (
    SECONDS=0
    trap 'echo "Group elapsed: ${SECONDS}s"' EXIT
    "$@"
)

for ((run=1; run<=count; run++)); do
    start=$SECONDS
    out="$batch/run-$run"
    mkdir -p "$out/mac" "$out/iphone"
    echo "Run $run/$count. Local output: $out/local.log"
    time_group run_mac > "$out/mac.log" 2>&1 &
    mac_pid=$!
    time_group run_iphone > "$out/iphone.log" 2>&1 &
    iphone_pid=$!
    time_group /usr/sbin/taskpolicy -b "${non_ui_command[@]}" > "$out/local.log" 2>&1 &
    local_pid=$!

    status=0
    wait "$mac_pid" || status=1
    wait "$iphone_pid" || status=1
    wait "$local_pid" || status=1

    for group in mac local iphone; do
        echo "$group group: $(awk '/^Group elapsed: / { print $3 }' "$out/$group.log")"
        grep '^test result:' "$out/$group.log" || true
        if (( status )); then tail -15 "$out/$group.log"; fi
    done
    if [[ ! -s "$out/mac/report.js" || ! -s "$out/iphone/report.js" ]]; then
        echo "The suite is missing a platform gallery report." >&2
        status=1
    fi
    if (( run == count || status )) && [[ -s "$out/mac/report.js" || -s "$out/iphone/report.js" ]]; then
        publish_start=$SECONDS
        python3 tests/ui/screen_gallery/gallery.py publish "$out/mac" "$out/iphone"
        echo "Gallery publication: $((SECONDS-publish_start))s"
    fi
    rm -rf "$out/mac" "$out/iphone"
    echo "Run $run: $((SECONDS-start))s; elapsed including setup: ${SECONDS}s"
    if (( status )); then exit "$status"; fi
done

install_start=$SECONDS
python3 packaging/apple/install_review_apps.py
echo "App verification: $((SECONDS-install_start))s; full suite: ${SECONDS}s"
