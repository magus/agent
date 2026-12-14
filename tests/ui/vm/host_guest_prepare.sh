#!/bin/bash
# Share the same local Apple runtime with the guest for this preparation only.
set -euo pipefail
input=$1
device=tests/apple/iphone/device.json
runtime=$(jq -er '.runtime' "$device")

image=$(xcrun simctl runtime list -j | jq -er --arg runtime "$runtime" '
    [.[] | select(.runtimeIdentifier == $runtime and .state == "Ready" and
        .signatureState == "Verified") | .path] |
    if length == 1 then .[0] else error("Expected one verified " + $runtime + " image") end
')
case "$image" in
    */AssetData/Restore/*.dmg) cp -cR "${image%/*}" "$input/Restore" ;;
    *.dmg)
        mkdir "$input/Restore"
        cp -c "$image" "$input/Restore/"
        ;;
    *) echo "Expected a simulator runtime disk image." >&2; exit 1 ;;
esac
cp "$device" tests/ui/vm/guest_prepare.sh "$input/"
