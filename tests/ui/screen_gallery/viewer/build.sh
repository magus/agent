#!/bin/bash
set -eu
output=$(cd "${1:?Pass the gallery output directory}" && pwd)
cd "$(dirname "$0")"

if ! cmp -s package-lock.json node_modules/.gallery-lock; then
    npm ci --prefer-offline --no-audit --no-fund
    cp package-lock.json node_modules/.gallery-lock
fi

npm run build
cp dist/viewer.js dist/viewer.css index.html "$output/"
