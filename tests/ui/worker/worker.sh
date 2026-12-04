#!/bin/bash
set -eu
cd "$(dirname "$0")/../../.."
repo=$PWD
session="$repo/.build/test-session"
"$session/require_background_desktop"
/usr/bin/shlock -p $$ -f "$session/worker/pid" || exit 1
trap 'rm -f "$session/worker/pid"' EXIT
work="$HOME/Library/Caches/agent-workspace-suite"

run_batch() {
    local job=$1
    local build_dir results
    local node_dir toolchain registry count run start exit_code platform
    node_dir=$(cat "$job/node-dir")
    toolchain=$(cat "$job/toolchain")
    registry=$(cat "$job/cargo-home")/registry
    count=$(cat "$job/count")
    case "$count" in 1|4) ;; *) return 2 ;; esac
    export PATH="$toolchain/bin:$node_dir:/usr/bin:/bin:/usr/sbin:/sbin"
    export CARGO_HOME="$work/cargo-home"
    export CARGO_NET_OFFLINE=true
    export AGENT_TEST_MAC_APP="$work/bundles/macos/Agent.app"
    export AGENT_TEST_SIMULATOR_APP="$work/bundles/simulator/Agent.app"
    export AGENT_TEST_SIMULATOR_DIR="$job/simulators"

    echo "Preparing workspace for $(id -un)"
    mkdir -p "$work" "$CARGO_HOME/registry" "$AGENT_TEST_SIMULATOR_DIR"
    cd "$work"
    rsync -a "$repo/Cargo.toml" "$repo/Cargo.lock" .
    for tree in src tests assets; do
        mkdir -p "$tree"
        rsync -a --delete "$repo/$tree/" "$tree/"
    done
    for platform in macos simulator; do
        mkdir -p "bundles/$platform/Agent.app"
        rsync -a --delete "$repo/.build/native/$platform/Agent.app/" "bundles/$platform/Agent.app/"
    done
    rsync -a "$registry/index" "$registry/cache" "$CARGO_HOME/registry/"
    for ((run=1; run<=count; run++)); do
        "$session/require_background_desktop"
        start=$SECONDS
        echo "Run $run of $count. Live output: $job/run-$run.log"
        exit_code=0
        rm -f target/screen-gallery/report.js
        cargo test --workspace > "$job/run-$run.log" 2>&1 || exit_code=$?
        echo "Run $run finished in $((SECONDS-start)) seconds (exit $exit_code)"
        grep '^test result:' "$job/run-$run.log" || true
        if (( exit_code != 0 )); then
            tail -30 "$job/run-$run.log"
            mkdir -p "$job/xctest"
            while IFS= read -r bundle; do
                [[ -d "$bundle" ]] || continue
                build_dir=${bundle%/Logs/Test/*}
                results="$job/xctest/${build_dir##*/}"
                mkdir -p "$results"
                ditto "$bundle" "$results/$(basename "$bundle")"
            done < <(sed -n 's/^[[:space:]]*\(\/Users\/tests\/.*\.xcresult\)$/\1/p' "$job/run-$run.log" | sort -u)
        fi
        if (( exit_code != 0 || run == count )); then
            if [[ -f target/screen-gallery/report.js ]]; then
                mkdir -p "$job/target"
                ditto target/screen-gallery "$job/target/screen-gallery"
                if ! bash tests/ui/screen_gallery/viewer/build.sh "$job/target/screen-gallery"; then
                    echo "Gallery viewer build failed" >&2
                    if (( exit_code == 0 )); then exit_code=1; fi
                else
                    echo "Gallery: $job/target/screen-gallery/index.html"
                fi
            fi
        fi
        if (( exit_code != 0 )); then return "$exit_code"; fi
    done
}
while true; do
    for job in "$session"/run.*; do
        [[ -f "$job/request" && ! -e "$job/started" && ! -e "$job/cancel" ]] || continue
        touch "$job/started"
        set -m
        (set -e; run_batch "$job") > "$job/suite.log" 2>&1 &
        batch=$!
        set +m
        while kill -0 "$batch" 2>/dev/null; do
            if [[ "$(stat -f %Su /dev/console)" == tests ]] || ! "$session/require_background_desktop"; then
                echo "Isolation lost. Stopping this batch." >> "$job/suite.log"
                kill -TERM -- "-$batch" 2>/dev/null || true
                break
            fi
            sleep 1
        done
        exit_code=0
        wait "$batch" || exit_code=$?
        # CoreSimulator owns these devices outside the Cargo process group.
        for registration in "$job"/simulators/*; do
            [[ -f "$registration" ]] || continue
            id=${registration##*/}
            if [[ "$id" =~ ^[[:xdigit:]]{8}(-[[:xdigit:]]{4}){3}-[[:xdigit:]]{12}$ ]]; then
                if /usr/bin/xcrun simctl delete "$id" >> "$job/suite.log" 2>&1; then
                    rm "$registration"
                else
                    echo "Could not delete disposable simulator $id" >> "$job/suite.log"
                    exit_code=1
                fi
            fi
        done
        echo "$exit_code" > "$job/status"
    done
    sleep 1
done
