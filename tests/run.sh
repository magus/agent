#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
repo=$PWD
worker="$repo/tests/ui/worker"
queue="$repo/.build/desktop-worker"
count=${1:-1}
case "$count" in
    1|4) ;;
    *) echo "Usage: tests/run.sh [1|4]" >&2; exit 2 ;;
esac
# if [[ "$(stat -f %Su /dev/console)" == tests ]]; then
#     echo "Switch back to your own desktop before starting the suite." >&2
#     exit 1
# fi

mkdir -p -m 700 "$queue"
if ! /usr/bin/shlock -p $$ -f "$queue/suite.lock"; then
    echo "Another suite is running." >&2
    exit 1
fi
batch=""
local_pid=""
mac_pid=""
cleanup() {
    if [[ -n "$local_pid" ]]; then kill -TERM -- "-$local_pid" 2>/dev/null || true; fi
    if [[ -n "$mac_pid" ]]; then kill -TERM -- "-$mac_pid" 2>/dev/null || true; fi
    if [[ -n "$batch" ]]; then
        for registration in "$batch"/simulators/*; do
            [[ -f "$registration" ]] || continue
            id=${registration##*/}
            if [[ "$id" =~ ^[0-9a-fA-F-]{36}$ ]]; then xcrun simctl delete "$id" || true; fi
        done
    fi
    rm -f "$queue/suite.lock"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
batch=$(python3 "$worker/scratch_directory.py" "$repo/.scratch" test-suite)
echo "Suite logs: $batch"
# if [[ ! -x "$queue/require_background_desktop" || "$worker/require_background_desktop.swift" -nt "$queue/require_background_desktop" ]]; then
#     swiftc "$worker/require_background_desktop.swift" -o "$queue/require_background_desktop"
# fi
# if ! python3 "$worker/command_worker.py" --ready; then
#     chmod +a "tests allow list,search,readattr" "$queue"
#     mkdir -p -m 700 "$queue/listener"
#     chmod +a "tests allow list,search,add_file,delete_child,readattr,writeattr" "$queue/listener"
#     echo "Starting Terminal in the tests login. This first start may need administrator approval."
#     sudo /bin/launchctl asuser "$(id -u tests)" /usr/bin/sudo -n -H -u tests /usr/bin/open -a Terminal "$worker/worker.sh"
#     for ((i=0; i<60; i++)); do
#         python3 "$worker/command_worker.py" --ready && break
#         sleep 1
#     done
# fi
# python3 "$worker/command_worker.py" /usr/bin/true
# chmod +a "tests allow search,readattr" "$batch"
mkdir "$batch/simulators"
export AGENT_TEST_SIMULATOR_DIR="$batch/simulators"
export AGENT_TEST_SIMULATOR_APP="$repo/.build/native/simulator/Agent.app"

gallery_fingerprint=$(python3 tests/ui/screen_gallery/gallery.py source-id)
export AGENT_GALLERY_SOURCE_FINGERPRINT="$gallery_fingerprint"

python3 packaging/apple/build.py macos > "$batch/build-mac.log" 2>&1 &
mac_build=$!
python3 packaging/apple/build.py simulator > "$batch/build-simulator.log" 2>&1 &
iphone_build=$!
error=0
wait "$mac_build" || { cat "$batch/build-mac.log"; error=1; }
wait "$iphone_build" || { cat "$batch/build-simulator.log"; error=1; }
if (( error )); then exit 1; fi
cargo test --workspace --no-run --message-format=json > "$batch/build.json"
test_binary=$(python3 -c 'import json,sys
for row in map(json.loads, sys.stdin):
    if row.get("target", {}).get("name") == "agent_client" and row.get("executable") and row["profile"]["test"]:
        print(row["executable"])' < "$batch/build.json")
test -x "$test_binary"
setup=$SECONDS
echo "Build and setup: ${setup}s"

for ((run=1; run<=count; run++)); do
    start=$SECONDS
    out="$batch/run-$run"
    mkdir -p "$out/mac" "$out/iphone"
    # chmod +a "tests allow search,readattr" "$out"
    # chmod +a "tests allow read,write,execute,append,delete_child,readattr,writeattr" "$out/mac"
    # chmod +a "$(id -un) allow list,search,delete_child,directory_inherit" "$out/mac"
    echo "Run $run/$count. Local output: $out/local.log"
    set -m
    # /usr/bin/time -p python3 "$worker/command_worker.py" /usr/bin/env \
    /usr/bin/time -p /usr/bin/env \
        "AGENT_TEST_MAC_APP=$repo/.build/native/macos/Agent.app" \
        "AGENT_GALLERY_DIR=$out/mac" "$test_binary" ::mac_ui:: > "$out/mac.log" 2>&1 &
    mac_pid=$!
    (
        export AGENT_TEST_LOCAL_SIMULATOR=1 AGENT_GALLERY_DIR="$out/iphone"
        /usr/bin/time -p cargo test --workspace --no-fail-fast -- --skip ::mac_ui::
    ) > "$out/local.log" 2>&1 &
    local_pid=$!
    set +m
    status=0
    wait "$mac_pid" || status=1
    mac_pid=""
    wait "$local_pid" || status=1
    local_pid=""
    for group in mac local; do
        echo "$group group: $(awk '/^real / { print $2 }' "$out/$group.log")s"
        grep '^test result:' "$out/$group.log" || true
        if (( status )); then tail -15 "$out/$group.log"; fi
    done
    if [[ ! -s "$out/mac/report.js" || ! -s "$out/iphone/report.js" ]]; then
        echo "The suite is missing a platform gallery report." >&2
        status=1
    fi
    if (( run == count || status )) && [[ -s "$out/mac/report.js" || -s "$out/iphone/report.js" ]]; then
        python3 tests/ui/screen_gallery/gallery.py publish "$out/mac" "$out/iphone"
    fi
    rm -rf "$out/mac" "$out/iphone"
    echo "Run $run: $((SECONDS-start))s; elapsed including setup: ${SECONDS}s"
    if (( status )); then exit "$status"; fi
done

python3 packaging/apple/install_review_apps.py
