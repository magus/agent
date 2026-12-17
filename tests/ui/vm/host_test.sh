#!/bin/bash
set -euo pipefail

host=$(cd "$(dirname "$0")" && pwd)/host.sh
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
cd "$root"
mkdir -p input output .build/tests
receipt=.build/tests/agent-mac-test-run.mac

expect_failure() {
    set +e
    # shellcheck source=tests/ui/vm/host.sh
    (source "$host" input output "$1") > log 2>&1
    local status=$?
    set -e
    test "$status" = 1
}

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
        expect_failure "$mode"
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

# Stop at the clone request. No Xcode archive or real VM is needed.
mkdir -p tests/ui/vm
: > tests/ui/vm/host_vm_prepare.sh
tart() {
    case "$*" in
        'list --format json') echo '[]' ;;
        'get agent-gallery-ready') [[ $sample == existing ]] ;;
        'get agent-mac-xctest --format json') printf '{"State":"%s"}\n' "$sample" ;;
        'get agent-gallery-ready --format json') echo '{"State":"suspended"}' ;;
        'clone agent-gallery-ready agent-mac-test-run') ;;
        'get agent-mac-test-run --format json') echo '{"MACAddress":"owned"}' ;;
        # Stand in for the Tart process until cleanup stops it.
        'run agent-mac-test-run '*) exec sleep 10 ;;
        'stop agent-mac-test-run '*) echo requested >> actions; return 1 ;;
        *) echo "$*" >> actions; return 1 ;;
    esac
}

for sample in existing running suspended stopped; do
    : > actions
    expect_failure prepare
    case "$sample" in
        existing) grep -q 'agent-gallery-ready already exists' log ;;
        running|suspended) grep -q 'Expected a stopped agent-mac-xctest' log ;;
        stopped) test "$(cat actions)" = 'clone agent-mac-xctest agent-mac-test-run'; continue ;;
    esac
    test ! -s actions
done

# A failed build must ask Tart to release the network before falling back to SIGTERM.
echo 'exit 1' > tests/ui/vm/host_build_tests.sh
: > actions
expect_failure mac
test "$(cat actions)" = requested
