#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
repo=$PWD
session="$repo/.build/test-session"
case "${1:-1}" in
    1|4) count=${1:-1} ;;
    *) echo "Usage: tests/ui/worker/run.sh [1|4]" >&2; exit 2 ;;
esac
mkdir -p "$session"
/usr/bin/shlock -p $$ -f "$session/client.lock" || {
    echo "Another suite invocation is using $session" >&2
    exit 1
}
trap 'rm -f "$session/client.lock"' EXIT
job=$(mktemp -d "$session/run.XXXXXX")
chmod +a "tests allow read,write,execute,append,readattr,writeattr" "$job"
echo "Suite logs: $job"
if [[ ! -x "$session/require_background_desktop" || tests/ui/worker/require_background_desktop.swift -nt "$session/require_background_desktop" ]]; then
    swiftc tests/ui/worker/require_background_desktop.swift -o "$session/require_background_desktop"
fi
if [[ "$(stat -f %Su /dev/console)" == tests ]]; then
    echo "Switch back to your own desktop before running the suite." >&2
    exit 1
fi

echo "Preparing signed Mac and simulator apps"
python3 packaging/apple/build.py macos > "$job/build-macos.log" 2>&1 &
mac_build=$!
python3 packaging/apple/build.py simulator > "$job/build-simulator.log" 2>&1 &
sim_build=$!
build_status=0
wait "$mac_build" || { build_status=1; tail -30 "$job/build-macos.log" >&2; }
wait "$sim_build" || { build_status=1; tail -30 "$job/build-simulator.log" >&2; }
if (( build_status != 0 )); then exit 1; fi

dirname "$(command -v node)" > "$job/node-dir"
rustc --print sysroot > "$job/toolchain"
printf '%s\n' "${CARGO_HOME:-$HOME/.cargo}" > "$job/cargo-home"
echo "$count" > "$job/count"
worker_alive() {
    [[ -f "$session/worker/pid" ]] || return 1
    local owner
    owner=$(ps -o user= -p "$(cat "$session/worker/pid")") || return 1
    [[ "${owner// /}" == tests ]]
}
if ! worker_alive; then
    mkdir -p "$session/worker"
    chmod +a "tests allow read,write,execute,append,delete_child,readattr,writeattr" "$session/worker"
    uid=$(id -u tests)
    echo "Starting the suite worker in the tests login"
    sudo /bin/launchctl asuser "$uid" /usr/bin/sudo -n -H -u tests \
        /usr/bin/open -a Terminal "$repo/tests/ui/worker/worker.sh"
fi

touch "$job/request"
echo "Waiting for the tests desktop"
for ((i=0; i<60; i++)); do
    [[ -f "$job/started" || -f "$job/status" ]] && break
    sleep 1
done
if [[ ! -f "$job/started" && ! -f "$job/status" ]]; then
    touch "$job/cancel"
    echo "The tests desktop did not accept the run. Check $session/worker." >&2
    exit 1
fi

printed=0
next_progress=0
last_progress=""
while true; do
    finished=0
    if [[ -s "$job/status" ]]; then finished=1; fi
    if [[ -f "$job/suite.log" ]]; then
        lines=$(wc -l < "$job/suite.log")
        if (( lines > printed )); then
            sed -n "$((printed+1)),$((lines))p" "$job/suite.log"
            printed=$lines
        fi
    fi
    if (( finished )); then
        echo "Batch finished in ${SECONDS}s including build and setup"
        exit "$(cat "$job/status")"
    fi
    if (( SECONDS >= next_progress )); then
        next_progress=$((SECONDS + 5))
        for ((run=count; run>=1; run--)); do
            output="$job/run-$run.log"
            [[ -f "$output" ]] || continue
            progress=$(awk '
                /^test .* \.\.\. (ok|FAILED)$/ { completed++ }
                /^Monitoring boot status/ { activity = "Booting iPhone simulator" }
                /^Test Case .* started\.$/ { activity = $0 }
                /^Test Case .* (passed|failed) \(/ { activity = "" }
                END {
                    if (completed || activity) {
                        printf "%d Rust tests finished", completed
                        if (activity) printf " · %s", activity
                    }
                }' "$output")
            if [[ -n "$progress" && "$run $progress" != "$last_progress" ]]; then
                echo "Run $run/$count · $progress"
                last_progress="$run $progress"
            fi
            break
        done
    fi
    if ! worker_alive; then echo "The tests worker exited unexpectedly." >&2; exit 1; fi
    sleep 1
done
