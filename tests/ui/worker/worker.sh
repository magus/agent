#!/bin/bash
set -eu
cd "$(dirname "$0")"
queue="../../../.build/desktop-worker/listener"
echo "Worker diagnostics: $PWD/$queue/worker.log"
exec /usr/bin/python3 command_worker.py --serve 2>> "$queue/worker.log"
