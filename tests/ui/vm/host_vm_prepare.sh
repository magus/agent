#!/bin/bash
# Transfer the selected Xcode and simulator runtime only during preparation.
set -euo pipefail
input=$1
device=tests/apple/iphone/device.json
runtime=$(jq -er '.runtime' "$device")

developer=$(xcode-select -p)
xcode=${developer%/Contents/Developer}
if [[ ! -x "$xcode/Contents/MacOS/Xcode" ]]; then
    echo "Select full Xcode on the host before preparing the VM." >&2
    exit 1
fi
xcodebuild -license check
xcodebuild -checkFirstLaunchStatus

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

# Transfer one archive over the shared mount. Leave the App Store receipt on the host.
echo "Packing $xcode for the VM"
aa archive -d "$xcode" -exclude-name _MASReceipt -a lz4 -t 2 -o "$input/Xcode.aar"
cp "$device" tests/ui/vm/vm_prepare.sh "$input/"
echo "VM inputs ready in ${SECONDS}s"
