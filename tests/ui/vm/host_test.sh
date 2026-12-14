#!/bin/bash
set -euo pipefail

host=$(cd "$(dirname "$0")" && pwd)/host.sh
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
cd "$root"
mkdir -p input output .build/tests
receipt=.build/tests/agent-mac-test-run.mac

# Exercise the real recovery path without contacting Tart or touching any host VM.
tart() {
    case "$*" in
        'list --format json') echo '[{"Name":"agent-mac-test-run","Source":"local"}]' ;;
        'get agent-mac-test-run --format json') echo '{"MACAddress":"owned","Running":true}' ;;
        'stop agent-mac-test-run') echo stopped >> actions ;;
        'delete agent-mac-test-run') echo deleted >> actions ;;
        'get agent-gallery-ready --format json') echo '{"State":"stopped"}' ;;
        *) echo "unexpected tart $*" >> actions; return 1 ;;
    esac
}

for mode in mac iphone gallery; do
    for sample in missing different owned; do
        : > actions
        if [[ $sample != missing ]]; then echo "$sample" > "$receipt"; fi

        # Even a recovered run must stop when the combined image is unavailable.
        set +e
        (source "$host" input output "$mode") > log 2>&1
        status=$?
        set -e
        test "$status" = 1
        if [[ $sample == owned ]]; then
            grep -q 'tests/run.sh prepare' log
            test "$(cat actions)" = $'stopped\ndeleted'
            test ! -e "$receipt"
        else
            grep -q 'Cannot verify ownership' log
            test ! -s actions
        fi
    done
done
