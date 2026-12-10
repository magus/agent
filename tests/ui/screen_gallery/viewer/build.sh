#!/bin/bash
set -eu
output=$(cd "${1:?Pass the gallery output directory}" && pwd)
cd "$(dirname "$0")"

if ! cmp -s package-lock.json node_modules/.gallery-lock; then
    npm ci --prefer-offline --no-audit --no-fund
    cp package-lock.json node_modules/.gallery-lock
fi

npm run build
cp dist/viewer.js dist/viewer.css "$output/"
viewer_version=$(shasum -a 256 dist/viewer.js | cut -c1-16)
report_version=$(shasum -a 256 "$output/report.js" | cut -c1-16)
sed -e "s|src=\"report.js\"|src=\"report.js?v=$report_version\"|" -e "s|src=\"viewer.js\"|src=\"viewer.js?v=$viewer_version\"|" index.html > "$output/index.html"
