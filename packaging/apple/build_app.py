#!/usr/bin/env python3
import argparse
from concurrent.futures import ThreadPoolExecutor
import contextlib
import datetime
import hashlib
import json
import os
import pathlib
import plistlib
import re
import shlex
import shutil
import subprocess
import tempfile

import build_inputs
import compile_assets
import render_icon
import sign_iphone


REPO_DIR = pathlib.Path(__file__).resolve().parents[2]


def main():
    parser = argparse.ArgumentParser(
        description="Build Agent for development on Mac, iPhone or the iPhone simulator.",
        allow_abbrev=False,
    )
    parser.add_argument(
        "platform", nargs="?", default="macos",
        choices=["macos", "iphone", "simulator"],
    )
    parser.add_argument("--debug", action="store_true", help="Include the debug overlay.")
    parser.add_argument(
        "--copy-to", type=pathlib.Path, help="Copy the signed app to a new path under the build lock.",
    )
    parser.add_argument(
        "--distribution", action="store_true", help="Build the Mac app for distribution.",
    )
    parser.add_argument(
        "--notarize", action="store_true", help="Build the distribution app and notarize it.",
    )
    args = parser.parse_args()
    if args.platform != "macos" and (args.distribution or args.notarize):
        parser.error("--distribution and --notarize apply only to Mac builds")

    os.chdir(REPO_DIR)
    with signed_app(
        args.platform,
        debug=args.debug,
        distribution=args.distribution,
        notarize=args.notarize,
    ) as app:
        if args.copy_to:
            app = shutil.copytree(app, args.copy_to, symlinks=True)
        print(app, flush=True)


@contextlib.contextmanager
def signed_app(
    platform,
    *,
    debug=False,
    distribution=False,
    notarize=False,
):
    development = not (distribution or notarize)
    if not development and platform != "macos":
        raise ValueError("Only Mac builds support distribution")

    platform_dir = REPO_DIR / ".build/native" / platform
    build_type = "development" if development else "distribution"
    destination = platform_dir / build_type / "Agent.app"

    # Both Mac builds share Cargo outputs. Keep the lock through installation.
    with build_inputs.build_lock(platform_dir):
        build(
            platform,
            destination=destination,
            debug=debug,
            notarize=notarize,
            development=development,
        )
        yield destination


def build(
    platform,
    *,
    destination,
    debug,
    notarize,
    development,
):
    match platform:
        case "macos":
            rust_target = "aarch64-apple-darwin"
            sdk = "macosx"
            minimum_version = "15.0"
            swift_target = f"arm64-apple-macosx{minimum_version}"
            deployment = {"MACOSX_DEPLOYMENT_TARGET": minimum_version}
        case "simulator":
            rust_target = "aarch64-apple-ios-sim"
            sdk = "iphonesimulator"
            minimum_version = "18.0"
            swift_target = f"arm64-apple-ios{minimum_version}-simulator"
            deployment = {"IPHONEOS_DEPLOYMENT_TARGET": minimum_version}
        case "iphone":
            rust_target = "aarch64-apple-ios"
            sdk = "iphoneos"
            minimum_version = "18.0"
            swift_target = f"arm64-apple-ios{minimum_version}"
            deployment = {"IPHONEOS_DEPLOYMENT_TARGET": minimum_version}
        case _:
            raise ValueError(f"Unsupported platform: {platform}")

    cargo_dir = pathlib.Path(".build/cargo")
    sdk_path = subprocess.check_output(["xcrun", "--sdk", sdk, "--show-sdk-path"], text=True).strip()
    build_env = os.environ | deployment | {"CARGO_TARGET_DIR": str(cargo_dir.resolve()), "SDKROOT": sdk_path}
    profile = os.environ.get("AGENT_NOTARY_PROFILE", "apple-notary")
    if notarize:
        subprocess.run(
            ["xcrun", "notarytool", "history", "--keychain-profile", profile],
            check=True, stdout=subprocess.DEVNULL,
        )

    cargo_command = ["cargo", "build", "--locked", "--lib", "--target", rust_target]
    if platform == "macos":
        cargo_command.extend(["--bin", "agent"])
    if not development:
        cargo_command.append("--release")
    subprocess.run(cargo_command, check=True, env=build_env)

    native_dir = cargo_dir / rust_target / ("debug" if development else "release")
    library = native_dir / "libagent_client.a"
    source_list = swift_sources(platform=platform, debug=debug)
    header = pathlib.Path("src/clients/apple/shared/bridge/AgentBridge.h")
    entitlements = None
    template = pathlib.Path("packaging/apple/Info.plist")
    service = native_dir / "agent"
    helper_source_list = []
    package_id = output(["cargo", "pkgid", "--locked"])
    version = package_id.rsplit("#", 1)[-1].rsplit("@", 1)[-1]
    identity = ""
    platform_input_list = []
    if platform == "macos":
        template = pathlib.Path("packaging/macos/Agent.app.template/Contents/Info.plist")
        helper_source_list = sorted(pathlib.Path("src/desktop_service/swift").glob("*.swift"))
        platform_input_list = [service, *helper_source_list]
        identity = mac_identity()
    elif platform == "simulator":
        entitlements = pathlib.Path("packaging/apple/simulator.entitlements")
        platform_input_list.append(entitlements)

    build_dir = destination.parent
    build_dir.mkdir(exist_ok=True)
    stamp = build_dir / "signed-inputs.json"
    with tempfile.TemporaryDirectory(prefix="build.", dir=build_dir) as stage:
        stage = pathlib.Path(stage)
        app_dir = stage / "Agent.app"
        executable_dir = prepare_bundle(
            app_dir,
            platform=platform,
            template=template,
            version=version,
            development=development,
        )
        asset_list = [stage / "Agent.icon", stage / "Agent.xcassets"]
        with build_inputs.build_lock(REPO_DIR / ".build/native/shared"):
            render_icon.render_icon()
            for asset in asset_list:
                shutil.copytree(REPO_DIR / "assets" / asset.name, asset)

        # Ship shader sources with the app and include them in the signed build receipt.
        resources = app_dir / "Contents/Resources" if platform == "macos" else app_dir
        resources.mkdir(exist_ok=True)
        for shader in (REPO_DIR / "src/clients/apple/shared").rglob("*.metal"):
            shutil.copy2(shader, resources / shader.name)

        # Use stable relative names for files copied into the temporary bundle.
        resource_list = [path for path in stage.rglob("*") if path.is_file()]
        inputs = {}
        compile_root = REPO_DIR
        if platform != "iphone":
            sdk_build_command = ["xcrun", "--sdk", sdk, "--show-sdk-build-version"]
            sdk_command_text = shlex.join(sdk_build_command)
            sdk_build_version = output(sdk_build_command)
            settings = {
                "platform": platform,
                "debug": debug,
                "SDK path": sdk_path,
                "Swift target": swift_target,
                "deployment target": deployment,
                "package ID": package_id,
                "signing identity": identity,
                "Swift version": output(["swiftc", "--version"]),
                "Xcode version": output(["xcodebuild", "-version"]),
                sdk_command_text: sdk_build_version,
            }
            # Store digests so configuration values stay out of receipts and logs.
            fixed_inputs = {
                name: hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()
                for name, value in settings.items()
            }
            fixed_inputs.update(build_inputs.file_hashes(resource_list, root=stage))
            recipes = [__file__, compile_assets.__file__, build_inputs.__file__]
            fixed_inputs.update(build_inputs.file_hashes(recipes, root=REPO_DIR))
            input_list = [library, header, *source_list, *platform_input_list]
            inputs = fixed_inputs | build_inputs.file_hashes(input_list)
            signature, diagnostic = verified_cdhash(destination)
            reasons = build_inputs.rebuild_reasons(
                stamp=stamp,
                inputs=inputs,
                signature=signature,
                diagnostic=diagnostic,
                command_outputs={sdk_command_text: sdk_build_version},
                notarize=notarize,
            )
            if not reasons:
                print(f"[{platform}] Reusing signed Agent.app", flush=True)
                return

            details = "\n".join(f"  {line}" for reason in reasons for line in reason.splitlines())
            print(f"[{platform}] Rebuilding Agent.app\n{details}", flush=True)

            # Compile the exact bytes recorded in the receipt, even if a source is edited mid-build.
            compile_root = stage / "inputs"
            for path in input_list:
                target = compile_root / path
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(path, target)
            snapshot = [compile_root / path for path in input_list]
            inputs = fixed_inputs | build_inputs.file_hashes(snapshot, root=compile_root)

        # The receipt omits this label so a new time or commit alone reuses the signed app.
        label = label_build(app_dir, platform=platform, version=version)

        def run_swiftc(argument_list):
            command = [
                "swiftc", "-whole-module-optimization", "-sdk", sdk_path, "-target", swift_target,
                "-module-cache-path", str(REPO_DIR / ".build/module-cache"),
                *argument_list,
            ]
            subprocess.run(command, check=True, env=build_env, cwd=compile_root)

        # The asset catalog, desktop helper and client write separate files. Sign after all finish.
        with ThreadPoolExecutor(max_workers=2) as pool:
            assets = pool.submit(
                compile_assets.compile_assets,
                app_dir,
                asset_list=asset_list,
                sdk=sdk,
                minimum_version=minimum_version,
            )

            if platform == "macos":
                helper = executable_dir / "desktop_service"
                desktop = pool.submit(run_swiftc, ["-O", *helper_source_list, "-o", helper])

            executable_name = "AgentApp" if platform == "macos" else "agent"
            compile_app(
                executable_dir / executable_name,
                run_swiftc=run_swiftc,
                library=library,
                source_list=source_list,
                header=header,
                entitlements=entitlements,
                debug=debug,
                optimize=not development,
            )

            assets.result()
            if platform == "macos":
                desktop.result()

        if platform == "macos":
            shutil.copy2(compile_root / service, executable_dir / "agent")
            sign_mac(app_dir, executable_dir=executable_dir, identity=identity)
        elif platform == "iphone":
            sign_iphone.sign_iphone(app_dir)
        else:
            subprocess.run(["codesign", "--force", "--sign", "-", str(app_dir)], check=True)

        if notarize:
            notarize_mac(app_dir, profile=profile)

        # Replace the previous build only after signing and requested checks pass.
        signature, diagnostic = verified_cdhash(app_dir)
        if diagnostic:
            raise ValueError(diagnostic)
        stamp.unlink(missing_ok=True)
        if destination.exists():
            if destination.is_dir() and not destination.is_symlink():
                shutil.rmtree(destination)
            else:
                destination.unlink()
        app_dir.rename(destination)
        if inputs:
            receipt = {"inputs": inputs, "signature": signature}
            stamp.write_text(json.dumps(receipt, sort_keys=True, indent=2))
        print(f"[{platform}] Built {label}", flush=True)


def prepare_bundle(
    app_dir,
    *,
    platform,
    template,
    version,
    development,
):
    if platform == "macos":
        executable_dir = app_dir / "Contents/MacOS"
        plist_path = app_dir / "Contents/Info.plist"
    else:
        executable_dir = app_dir
        plist_path = app_dir / "Info.plist"
    executable_dir.mkdir(parents=True)
    info = plistlib.loads(template.read_bytes())
    if info["CFBundleIdentifier"] != "com.iamnoah.agent":
        raise ValueError("All Agent builds must use com.iamnoah.agent")
    info["CFBundleShortVersionString"] = version
    if platform != "macos":
        info["CFBundleSupportedPlatforms"] = ["iPhoneOS" if platform == "iphone" else "iPhoneSimulator"]

    if development:
        info["AgentBuild"] = "development"

    plist_path.write_bytes(plistlib.dumps(info))
    return executable_dir


def label_build(app_dir, *, platform, version):
    now = datetime.datetime.now()
    built = f"{now:%Y-%m-%d %H:%M}"
    commit = output(["git", "rev-parse", "--short", "HEAD"])

    # Uncommitted notes and tests do not change the app.
    source_list = ["Cargo.lock", "Cargo.toml", "assets", "packaging", "src"]
    if output(["git", "status", "--porcelain", "--", *source_list]):
        commit += "-dirty"

    label = f"{version} · {built} · {commit}"
    plist_path = app_dir / ("Contents/Info.plist" if platform == "macos" else "Info.plist")
    info = plistlib.loads(plist_path.read_bytes())
    info["CFBundleVersion"] = f"{now:%Y%m%d.%H%M}"
    info["AgentBuildLabel"] = label
    plist_path.write_bytes(plistlib.dumps(info))

    if platform != "macos":
        # Production builds have no debug overlay. iPhone Settings lists these under Apps > Agent,
        # below an "Agent Settings" header that iOS always adds.
        row_list = [
            {"Type": "PSTitleValueSpecifier", "Title": title, "Key": f"build.{title}", "DefaultValue": value}
            for title, value in [("Version", version), ("Built", built), ("Commit", commit)]
        ]
        settings = app_dir / "Settings.bundle"
        settings.mkdir()
        page = {"PreferenceSpecifiers": row_list}
        (settings / "Root.plist").write_bytes(plistlib.dumps(page))

    return label


def output(command):
    return subprocess.check_output(command, stderr=subprocess.STDOUT, text=True).strip()


def verified_cdhash(app_dir):
    if not app_dir.exists():
        return None, f"{app_dir}: missing"

    verify = ["codesign", "--verify", "--deep", "--strict", str(app_dir)]
    display = ["codesign", "--display", "--verbose=4", str(app_dir)]
    try:
        output(verify)
        details = output(display)
    except subprocess.CalledProcessError as error:
        command = shlex.join(error.cmd)
        return None, f"{command} (exit {error.returncode})\n{error.output.rstrip()}".rstrip()

    match = re.search(r"^CDHash=(.+)$", details, re.MULTILINE)
    if not match:
        return None, f"{shlex.join(display)}: no CDHash in output\n{details}"
    return match.group(1), None


def swift_sources(*, platform, debug):
    source_dir = pathlib.Path("src/clients/apple")
    target = "macos" if platform == "macos" else "ios"
    shared_source_list = sorted((source_dir / "shared").rglob("*.swift"))
    platform_source_list = sorted((source_dir / target).rglob("*.swift"))
    source_list = shared_source_list + platform_source_list
    if debug:
        source_list.extend(sorted((source_dir / "debug").rglob("*.swift")))
    return source_list


def compile_app(
    executable,
    *,
    run_swiftc,
    library,
    source_list,
    header,
    entitlements,
    debug,
    optimize,
):
    arguments = [
        "-swift-version", "5", "-parse-as-library", "-import-objc-header", header,
        *source_list, "-L", library.parent, "-lagent_client",
        "-framework", "Security", "-framework", "SystemConfiguration", "-framework", "CoreFoundation",
    ]
    if optimize:
        arguments.append("-O")
    if debug:
        arguments.extend(["-D", "AGENT_DEBUG"])
    if entitlements:
        arguments.extend([
            "-Xlinker", "-sectcreate", "-Xlinker", "__TEXT", "-Xlinker", "__entitlements",
            "-Xlinker", entitlements,
        ])

    run_swiftc([*arguments, "-o", executable])


def mac_identity():
    requested = os.environ.get("AGENT_SIGNING_IDENTITY")
    listing = output(["security", "find-identity", "-v", "-p", "codesigning"])
    identities = re.findall(r'([0-9A-Fa-f]{40}) "(Developer ID Application: [^"]*)"', listing)
    matches = [digest for digest, name in identities if requested is None or name == requested]
    if len(matches) != 1:
        raise SystemExit("Expected one matching Developer ID Application identity")
    return matches[0]


def sign_mac(app_dir, *, executable_dir, identity):
    command = ["codesign", "--force", "--options", "runtime", "--timestamp", "--sign", identity]
    for filename, identifier in [
        ("desktop_service", "com.iamnoah.agent.desktop_service"),
        ("agent", "com.iamnoah.agent"),
    ]:
        subprocess.run(command + ["--identifier", identifier, str(executable_dir / filename)], check=True)
    subprocess.run(command + [str(app_dir)], check=True)


def notarize_mac(app_dir, *, profile):
    archive = app_dir.parent / "Agent.zip"
    subprocess.run(["ditto", "-c", "-k", "--keepParent", str(app_dir), str(archive)], check=True)
    subprocess.run(
        ["xcrun", "notarytool", "submit", str(archive), "--keychain-profile", profile, "--wait"],
        check=True,
    )
    subprocess.run(["xcrun", "stapler", "staple", str(app_dir)], check=True)
    subprocess.run(["xcrun", "stapler", "validate", str(app_dir)], check=True)
    subprocess.run(["spctl", "--assess", "--type", "execute", str(app_dir)], check=True)


if __name__ == "__main__":
    main()
