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
usage() {
    echo "Usage: tests/run.sh [1|4|resume <batch>|mac [scenario]|iphone [scenario]|gallery|prepare|mac-update|non-ui]" >&2
    exit 2
}

export AGENT_GALLERY_SCENARIO=""
count=1
case "$mode" in
    resume)
        [[ $# == 2 && -n $2 ]] || usage
        count=4
        ;;
    mac|iphone)
        [[ $# == 1 || ( $# == 2 && -n $2 ) ]] || usage
        AGENT_GALLERY_SCENARIO=${2:-}
        ;;
    4) [[ $# == 1 ]] || usage; count=4 ;;
    1|gallery|prepare|mac-update) (( $# <= 1 )) || usage ;;
    *) usage ;;
esac
(umask 077 && mkdir -p "$queue")
if ! /usr/bin/shlock -p $$ -f "$queue/suite.lock"; then
    echo "Another suite is running." >&2
    exit 1
fi
input=""

cleanup() {
    local status=$?
    if [[ -n "$input" ]]; then
        rm -rf "$input"
    fi
    rm -f "$queue/suite.lock"
    exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

gallery=tests/ui/screen_gallery/gallery.py
run=0
passed=0
if [[ $mode == resume ]]; then
    batch=$(cd -P -- "$2" && pwd)
    if [[ ${batch%/*} != "$repo/.scratch" || ! -s "$batch/repeat.id" ]]; then
        echo "Expected a tests/run.sh 4 batch under .scratch/." >&2
        exit 1
    fi
    while [[ -d "$batch/run-$((run+1))" ]]; do
        run=$((run+1))
        if [[ -f "$batch/pass-$run" ]]; then passed=$((passed+1)); fi
    done
    if (( run == 0 || passed >= count )); then
        echo "Cannot resume this batch: $passed passes in $run attempts." >&2
        exit 1
    fi
else
    mkdir -p "$repo/.scratch"
    base="$repo/.scratch/$(date +%Y-%m-%d-%H-%M)-tests"
    batch=$base
    number=1
    while [[ -e "$batch" || -L "$batch" ]]; do
        number=$((number + 1))
        printf -v batch '%s-%03d' "$base" "$number"
    done
    mkdir -m 700 "$batch"
fi
echo "Suite logs: $batch"
input=$(mktemp -d "$batch/input.XXXXXX")
if [[ $mode == prepare || $mode == mac-update ]]; then
    mkdir "$batch/output"
    "$vm/host.sh" "$input" "$batch/output" "$mode"
    exit
fi

check_repeat_inputs() {
    local current
    current=$(python3 "$gallery" source-id --suite) || return 1
    if [[ "$current" != "$(<"$batch/repeat.id")" ]]; then
        echo "Test inputs changed. Start a new batch with tests/run.sh 4." >&2
        return 1
    fi
}

if [[ $mode == 4 ]]; then
    python3 "$gallery" source-id --suite > "$batch/repeat.id"
elif [[ $mode == resume ]]; then
    check_repeat_inputs
    echo "Resuming with $passed/$count passes after $run attempts. $((count-passed)) more needed."
fi
gallery_fingerprint=$(python3 "$gallery" source-id)
export AGENT_GALLERY_SOURCE_FINGERPRINT="$gallery_fingerprint"

# Both platforms use the same Rust runner. Build it before the background workspace
# tests take Cargo's build lock.
build_start=$SECONDS
/usr/bin/nice -n 10 cargo test --lib --no-run --message-format=json > "$batch/build.json"
test_binary=$(jq -er '
    select(.target.name == "agent_client" and .profile.test and .executable) | .executable
' "$batch/build.json")
cp "$test_binary" "$input/gallery-tests"
echo "Gallery runner build: $((SECONDS-build_start))s"

run_vm() {
    local platforms=$1
    local result=0
    local capture="$out/captured"
    local item

    # Only this folder is writable from the VM. Keep host logs outside it.
    mkdir "$capture" || return 1
    "$vm/host.sh" "$input" "$capture" "$platforms" || result=$?
    for item in "$capture"/*; do
        [[ -e "$item" ]] || continue
        mv "$item" "$out/" || return 1
    done
    rmdir "$capture" || return 1
    return "$result"
}

time_group() (
    group_start=$SECONDS
    result=0
    "$@" || result=$?
    echo "Group elapsed: $((SECONDS-group_start))s"
    exit "$result"
)

vm_startup_failed() {
    # Only retry a failure before either platform started testing.
    [[ $vm_status == 1 && $local_status == 0 && -s "$out/local.log" ]] || return 1
    [[ ! -e "$out/mac.log" && ! -e "$out/iphone.log" ]] || return 1
    [[ ! -e "$out/mac" && ! -e "$out/iphone" ]] || return 1
    grep -Fxq -e "Tart exited before the VM was ready." \
        -e "The VM did not mount the gallery inputs before the timeout." "$out/vm.log"
}

max_vm_retries=2
vm_retries=0
while (( passed < count )); do
    run=$((run+1))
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
    vm_pid=$!
    vm_status=0
    local_status=0
    group_list=(vm mac iphone)
    if [[ $mode != gallery ]]; then
        echo "Attempt $run. $passed/$count passed. Local output: $out/local.log"
        time_group /usr/sbin/taskpolicy -b "${non_ui_command[@]}" > "$out/local.log" 2>&1 &
        local_pid=$!
        group_list+=(local)
    fi

    wait "$vm_pid" || vm_status=$?
    if [[ $mode != gallery ]]; then wait "$local_pid" || local_status=$?; fi
    if (( vm_status || local_status )); then status=1; fi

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
    if (( count == 4 )); then check_repeat_inputs; fi
    if [[ -s "$out/mac/report.json" || -s "$out/iphone/report.json" ]]; then
        publish_start=$SECONDS
        publish=(python3 "$gallery" publish "$out/mac" "$out/iphone")
        # A new or changed screen also fails the VM. Only a failed test keeps it out of the gallery.
        if [[ $local_status != 0 || ! -e "$out/mac/passed" || ! -e "$out/iphone/passed" ]]; then
            publish+=(--failed)
        elif (( passed + 1 < count )); then
            publish+=(--check-only)
        fi
        "${publish[@]}" || status=1
        echo "Gallery check: $((SECONDS-publish_start))s"
    fi

    echo "Attempt $run: $((SECONDS-start))s; elapsed including setup: ${SECONDS}s"
    if (( status )); then
        echo "Attempt $run failed. See $out" >&2
        if (( count == 1 )); then exit 1; fi

        echo "$passed/$count passes saved. $((count-passed)) more needed." >&2
        if vm_startup_failed; then
            if (( vm_retries < max_vm_retries )); then
                vm_retries=$((vm_retries+1))
                echo "VM startup failed. Retrying automatically ($vm_retries/$max_vm_retries)."
                continue
            fi
            echo "VM startup failed $((vm_retries+1)) times in a row. Check the VM before resuming." >&2
        else
            echo "Investigate the failure and any gallery differences. Fix the cause when possible." >&2
            echo "If the failure looks like a flake, resume to collect the remaining passes." >&2
        fi
        echo "Resume only with unchanged code, tests and references." >&2
        printf '  tests/run.sh resume %q\n' "$batch" >&2
        exit 1
    fi
    vm_retries=0
    touch "$batch/pass-$run"
    passed=$((passed+1))
    rm -rf "$out/mac" "$out/iphone"
done

if (( count == 4 )); then echo "$passed passed in $run attempts."; fi
if [[ $mode == gallery ]]; then exit 0; fi

install_start=$SECONDS
python3 packaging/apple/install_review_apps.py

# Compare the copy launched in each VM with the verified MacBook executable.
mac_hash=$(shasum -a 256 .build/native/macos/development/Agent.app/Contents/MacOS/AgentApp | cut -d ' ' -f 1)
for ((attempt=1; attempt<=run; attempt++)); do
    [[ -f "$batch/pass-$attempt" ]] || continue
    if [[ $(<"$batch/run-$attempt/mac.sha256") != "$mac_hash" ]]; then
        echo "The Mac executable in run $attempt differs from the MacBook review app." >&2
        exit 1
    fi
done
echo "Mac executable matched in every passing run: $mac_hash"
echo "App verification: $((SECONDS-install_start))s; full suite: ${SECONDS}s"
