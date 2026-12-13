#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
repo=$PWD
vm="$repo/tests/ui/mac_vm"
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

# Monitor one process group containing all builds and test workers.
if [[ ${1:-} != --monitored ]]; then
    exec python3 "$vm/watch_desktop.py" /bin/bash "$repo/tests/run.sh" --monitored "$@"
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
    mac|prepare-mac|iphone|gallery) count=1 ;;
    *) echo "Usage: tests/run.sh [1|4|mac|prepare-mac|iphone|gallery|non-ui]" >&2; exit 2 ;;
esac
if [[ $mode != iphone ]] && ! tart get agent-mac-xctest >/dev/null; then
    echo "Set up the local agent-mac-xctest VM as described in docs/tests/tests.md." >&2
    exit 1
fi

(umask 077 && mkdir -p "$queue")
if ! /usr/bin/shlock -p $$ -f "$queue/suite.lock"; then
    echo "Another suite is running." >&2
    exit 1
fi
batch=""
export AGENT_TEST_SIMULATOR_DIR="$queue/simulators"

recover_simulators() {
    local registration token devices id
    for registration in "$AGENT_TEST_SIMULATOR_DIR"/*; do
        [[ -f "$registration" ]] || continue
        token=${registration##*/}
        [[ "$token" =~ ^[0-9a-f-]{36}$ ]] || return 1
        devices=$(xcrun simctl list devices -j) || return 1
        id=$(jq -r --arg name "Agent UI tests $token" '
            [.devices[][] | select(.name == $name)] |
            if length > 1 then error("Duplicate test simulator") else .[0].udid // empty end
        ' <<< "$devices") || return 1
        if [[ -n "$id" ]]; then
            xcrun simctl delete "$id" || return 1
        fi
        rm -f "$registration" || return 1
    done
}

cleanup() {
    local status=$?
    if [[ $mode != mac && $mode != prepare-mac ]]; then
        recover_simulators || status=1
    fi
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
if [[ $mode != mac && $mode != prepare-mac ]]; then
    mkdir -p "$AGENT_TEST_SIMULATOR_DIR"
    recover_simulators
fi
export AGENT_TEST_SIMULATOR_APP="$repo/.build/native/simulator/Agent.app"

if [[ $mode == prepare-mac ]]; then
    mkdir "$batch/input" "$batch/output"
    AGENT_TEST_DIR="$queue" "$vm/host.sh" "$batch/input" "$batch/output" prepare
    exit
fi

gallery_fingerprint=$(python3 tests/ui/screen_gallery/gallery.py source-id)
export AGENT_GALLERY_SOURCE_FINGERPRINT="$gallery_fingerprint"

# Both platforms use the same Rust runner. Build it before the background workspace
# tests take Cargo's build lock.
build_start=$SECONDS
mkdir "$batch/input"
/usr/bin/nice -n 10 cargo test --lib --no-run --message-format=json > "$batch/build.json"
test_binary=$(jq -er '
    select(.target.name == "agent_client" and .profile.test and .executable) | .executable
' "$batch/build.json")
cp "$test_binary" "$batch/input/gallery-tests"
echo "Gallery runner build: $((SECONDS-build_start))s"

run_mac() {
    if (( run == 1 )); then
        /usr/bin/nice -n 10 python3 packaging/apple/build.py macos > "$batch/build-mac.log" 2>&1
        echo "Mac app ready after ${SECONDS}s"
    fi
    AGENT_TEST_DIR="$queue" "$vm/host.sh" "$batch/input" "$out/mac"
}

run_iphone() {
    if (( run == 1 )); then
        /usr/bin/nice -n 10 python3 packaging/apple/build.py simulator > "$batch/build-simulator.log" 2>&1
    fi
    echo "iPhone app ready after ${SECONDS}s"
    AGENT_GALLERY_DIR="$out/iphone" /usr/bin/nice -n 10 \
        "$batch/input/gallery-tests" ::screen_gallery::runners::iphone:: --nocapture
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
    case "$mode" in
        mac) time_group run_mac; exit ;;
        iphone) time_group run_iphone; exit ;;
        gallery)
            status=0
            time_group run_mac > "$out/mac.log" 2>&1 &
            wait "$!" || status=1
            time_group run_iphone > "$out/iphone.log" 2>&1 &
            wait "$!" || status=1
            group_list=(mac iphone)
            ;;
        1|4)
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

            group_list=(mac local iphone)
            ;;
    esac

    for group in "${group_list[@]}"; do
        echo "$group group: $(awk '/^Group elapsed: / { print $3 }' "$out/$group.log")"
        grep '^test result:' "$out/$group.log" || true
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
echo "App verification: $((SECONDS-install_start))s; full suite: ${SECONDS}s"
