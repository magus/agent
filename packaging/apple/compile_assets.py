import plistlib
import subprocess


def compile_assets(app_dir, *, asset_list, sdk, minimum_version):
    match sdk:
        case "macosx":
            resource_dir = app_dir / "Contents/Resources"
            plist_path = app_dir / "Contents/Info.plist"
            device_list = ["mac"]
        case "iphonesimulator" | "iphoneos":
            resource_dir = app_dir
            plist_path = app_dir / "Info.plist"
            device_list = ["iphone", "ipad"]
        case _:
            raise ValueError(f"Unsupported asset SDK: {sdk}")

    resource_dir.mkdir(parents=True, exist_ok=True)
    metadata_path = app_dir.parent / "asset-info.plist"
    command = [
        "xcrun", "actool", *asset_list,
        "--compile", str(resource_dir),
        "--platform", sdk,
        "--minimum-deployment-target", minimum_version,
        "--app-icon", "Agent",
        "--output-partial-info-plist", str(metadata_path),
    ]
    for device in device_list:
        command.extend(["--target-device", device])
    subprocess.run(command, check=True)

    info = plistlib.loads(plist_path.read_bytes())
    asset_info = plistlib.loads(metadata_path.read_bytes())
    info.update(asset_info)
    plist_path.write_bytes(plistlib.dumps(info))
