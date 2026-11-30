#!/usr/bin/env python3
import argparse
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
import compile_icon
import render_icon
import sign_iphone


def main():
    parser = argparse.ArgumentParser(description="Build the native Agent app.")
    parser.add_argument(
        "platform", nargs="?", default="macos",
        choices=["macos", "iphone", "simulator"],
    )
    parser.add_argument(
        "--workspace-service", type=pathlib.Path,
        help="JSON file with the local service address, name, and public certificate.",
    )
    parser.add_argument("--notarize", action="store_true")
    parser.add_argument("--dist", action="store_true", help="Also copy the Mac app to dist/Agent.app.")
    args = parser.parse_args()
    if (args.notarize or args.dist) and args.platform != "macos":
        parser.error("--notarize and --dist apply only to Mac builds")

    repo_dir = pathlib.Path(__file__).resolve().parents[2]
    os.chdir(repo_dir)
    output_dir = repo_dir / ".build/native" / args.platform
    with build_inputs.build_lock(output_dir):
        build(args, repo_dir=repo_dir, output_dir=output_dir)


def build(args, *, repo_dir, output_dir):
    platform = args.platform
    match platform:
        case "macos":
            rust_target = "aarch64-apple-darwin"
            swift_target = "arm64-apple-macosx15.0"
            sdk = "macosx"
            deployment = {"MACOSX_DEPLOYMENT_TARGET": "15.0"}
        case "simulator":
            rust_target = "aarch64-apple-ios-sim"
            swift_target = "arm64-apple-ios18.0-simulator"
            sdk = "iphonesimulator"
            deployment = {"IPHONEOS_DEPLOYMENT_TARGET": "18.0"}
        case "iphone":
            rust_target = "aarch64-apple-ios"
            swift_target = "arm64-apple-ios18.0"
            sdk = "iphoneos"
            deployment = {"IPHONEOS_DEPLOYMENT_TARGET": "18.0"}
        case _:
            raise ValueError(f"Unsupported platform: {platform}")

    cargo_dir = pathlib.Path(".build/cargo")
    sdk_path = subprocess.check_output(["xcrun", "--sdk", sdk, "--show-sdk-path"], text=True).strip()
    build_env = os.environ | deployment | {"CARGO_TARGET_DIR": str(cargo_dir.resolve()), "SDKROOT": sdk_path}
    if args.workspace_service:
        configured = json.loads(args.workspace_service.read_bytes())
        device = {key: configured[key] for key in ("address", "name", "certificate")}
        build_env["AGENT_WORKSPACE_SERVICE_JSON"] = json.dumps(device, separators=(",", ":"))
    profile = os.environ.get("AGENT_NOTARY_PROFILE", "apple-notary")
    if args.notarize:
        subprocess.run(
            ["xcrun", "notarytool", "history", "--keychain-profile", profile],
            check=True, stdout=subprocess.DEVNULL,
        )

    cargo_command = ["cargo", "build", "--locked", "--lib", "--target", rust_target]
    if platform == "macos":
        cargo_command.extend(["--bin", "agent"])
    subprocess.run(cargo_command, check=True, env=build_env)

    native_dir = cargo_dir / rust_target / "debug"
    library = native_dir / "libagent_client.a"
    source_list = swift_sources(platform=platform)
    header = pathlib.Path("src/clients/apple/shared/bridge/AgentBridge.h")
    entitlements = pathlib.Path("packaging/apple/simulator.entitlements")
    template = pathlib.Path("packaging/apple/Info.plist")
    service = native_dir / "agent"
    helper_source_list = []
    package_id = ""
    identity = ""
    platform_input_list = []
    if platform == "macos":
        template = pathlib.Path("packaging/macos/Agent.app.template/Contents/Info.plist")
        helper_source_list = sorted(pathlib.Path("src/desktop_service/swift").glob("*.swift"))
        platform_input_list = [service, *helper_source_list]
        package_id = output(["cargo", "pkgid", "--locked"])
        identity = mac_identity()
    elif platform == "simulator":
        platform_input_list.append(entitlements)

    destination = output_dir / "Agent.app"
    stamp = output_dir / "signed-inputs.json"
    with tempfile.TemporaryDirectory(prefix="build.", dir=output_dir) as stage:
        stage = pathlib.Path(stage)
        app_dir = stage / "Agent.app"
        executable_dir = prepare_bundle(
            app_dir,
            platform=platform,
            template=template,
            package_id=package_id,
        )
        resource_dir = app_dir / ("Contents/Resources" if platform == "macos" else "")
        icon_dir = stage / "Agent.icon"
        with build_inputs.build_lock(repo_dir / ".build/native/shared"):
            render_icon.render_icon()
            shutil.copytree("assets/Agent.icon", icon_dir)
            prepare_renderer(resource_dir / "markdown")

        # Use stable relative names for files copied into the temporary bundle.
        resource_list = [path for path in stage.rglob("*") if path.is_file()]
        inputs = {}
        compile_root = repo_dir
        if platform != "iphone":
            sdk_build_command = ["xcrun", "--sdk", sdk, "--show-sdk-build-version"]
            sdk_command_text = shlex.join(sdk_build_command)
            sdk_build_version = output(sdk_build_command)
            settings = {
                "platform": args.platform,
                "SDK path": sdk_path,
                "Swift target": swift_target,
                "deployment target": deployment,
                "package ID": package_id,
                "signing identity": identity,
                "workspace service configuration": build_env.get("AGENT_WORKSPACE_SERVICE_JSON"),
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
            recipes = [__file__, compile_icon.__file__, build_inputs.__file__]
            fixed_inputs.update(build_inputs.file_hashes(recipes, root=repo_dir))
            input_list = [library, header, *source_list, *platform_input_list]
            inputs = fixed_inputs | build_inputs.file_hashes(input_list)
            signature, diagnostic = verified_cdhash(destination)
            reasons = build_inputs.rebuild_reasons(
                stamp=stamp,
                inputs=inputs,
                signature=signature,
                diagnostic=diagnostic,
                command_outputs={sdk_command_text: sdk_build_version},
                notarize=args.notarize,
            )
            if not reasons:
                print(f"[{args.platform}] Reusing signed Agent.app", flush=True)
                if args.dist:
                    publish_dist(destination, repo_dir=repo_dir)
                return

            details = "\n".join(f"  {line}" for reason in reasons for line in reason.splitlines())
            print(f"[{args.platform}] Rebuilding Agent.app\n{details}", flush=True)

            # Compile the exact bytes recorded in the receipt, even if a source is edited mid-build.
            compile_root = stage / "inputs"
            for path in input_list:
                target = compile_root / path
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(path, target)
            snapshot = [compile_root / path for path in input_list]
            inputs = fixed_inputs | build_inputs.file_hashes(snapshot, root=compile_root)

        compile_icon.compile_icon(app_dir, platform=platform, icon_dir=icon_dir)
        compile_app(
            executable_dir,
            platform=platform,
            sdk_path=sdk_path,
            swift_target=swift_target,
            library=library,
            source_list=source_list,
            header=header,
            entitlements=entitlements,
            service=service,
            helper_source_list=helper_source_list,
            build_env=build_env,
            compile_root=compile_root,
            module_cache=repo_dir / ".build/module-cache",
        )
        if platform == "macos":
            sign_mac(app_dir, executable_dir=executable_dir, identity=identity)
        elif platform == "iphone":
            sign_iphone.sign_iphone(app_dir)
        else:
            subprocess.run(["codesign", "--force", "--sign", "-", str(app_dir)], check=True)

        if args.notarize:
            notarize(app_dir, profile=profile)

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
    print(destination, flush=True)

    if args.dist:
        publish_dist(destination, repo_dir=repo_dir)


def prepare_bundle(app_dir, *, platform, template, package_id):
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
    if platform == "macos":
        version = package_id.rsplit("#", 1)[-1].rsplit("@", 1)[-1]
        info["CFBundleShortVersionString"] = version
        info["CFBundleVersion"] = version
    else:
        info["CFBundleSupportedPlatforms"] = ["iPhoneOS" if platform == "iphone" else "iPhoneSimulator"]
    plist_path.write_bytes(plistlib.dumps(info))
    return executable_dir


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


def prepare_renderer(resource_dir):
    source_dir = pathlib.Path("assets/markdown")
    output_dir = pathlib.Path(".build/markdown")
    output_dir.mkdir(parents=True, exist_ok=True)
    stamp = output_dir / "renderer.sha256"
    renderer = output_dir / "renderer.js"
    package_dir = source_dir / "node_modules/@pierre"
    resource_by_name = {
        "Words-LICENSE.md": package_dir / "words/LICENSE.md",
        "Words-NOTICE.md": package_dir / "words/NOTICE.md",
        "Highlights-NOTICE.md": package_dir / "highlights/NOTICE.md",
        "renderer.js": renderer,
    }
    output_list = list(resource_by_name.values())
    settings = [output(["node", "--version"]), output(["npm", "--version"]), build_inputs.fingerprint([__file__])]

    # Keep the package layout used by its npm build script.
    with tempfile.TemporaryDirectory(dir=output_dir) as stage:
        stage = pathlib.Path(stage).resolve()
        package = stage / source_dir
        shutil.copytree(
            source_dir,
            package,
            ignore=shutil.ignore_patterns("node_modules", "fixtures", "*.test.js", "index.html", "style.css", ".DS_Store"),
        )
        source_list = [path for path in package.rglob("*") if path.is_file()]
        key = build_inputs.fingerprint(source_list, settings=settings, root=package)
        outputs_exist = all(path.is_file() for path in output_list)
        reusable = outputs_exist and build_inputs.matches(stamp, key + build_inputs.fingerprint(output_list))
        if not reusable:
            subprocess.run(
                ["npm", "--prefix", str(package), "ci", "--ignore-scripts", "--no-audit", "--no-fund"],
                check=True,
            )
            subprocess.run(["npm", "--prefix", str(package), "run", "build"], check=True)
            generated = stage / output_dir / "renderer.js"
            generated.replace(renderer)
            # Keep the locked dependencies available to the standalone renderer tests.
            installed = source_dir / "node_modules"
            if installed.is_dir():
                installed.rename(stage / "previous-node-modules")
            (package / "node_modules").rename(installed)
            stamp.write_text(key + build_inputs.fingerprint(output_list))
            print("Built shared Markdown renderer", flush=True)

    resource_dir.mkdir(parents=True)
    resource_by_name.update({
        "index.html": source_dir / "index.html", "style.css": source_dir / "style.css",
    })
    for name, source in resource_by_name.items():
        shutil.copy2(source, resource_dir / name)


def swift_sources(*, platform):
    source_dir = pathlib.Path("src/clients/apple")
    source_list = []
    for feature in ["bridge", "chat", "chatgpt", "devices"]:
        source_list.extend(sorted((source_dir / "shared" / feature).glob("*.swift")))
    if platform == "macos":
        source_list.extend(sorted((source_dir / "macos").glob("*.swift")))
    else:
        source_list.extend(sorted((source_dir / "ios").glob("*.swift")))

    return source_list


def compile_app(
    executable_dir,
    *,
    platform,
    sdk_path,
    swift_target,
    library,
    source_list,
    header,
    entitlements,
    service,
    helper_source_list,
    build_env,
    compile_root,
    module_cache,
):
    command = [
        "swiftc", "-swift-version", "5", "-parse-as-library", "-sdk", sdk_path,
        "-target", swift_target, "-module-cache-path", str(module_cache),
        "-import-objc-header", str(header),
        *map(str, source_list), "-L", str(library.parent), "-lagent_client",
        "-framework", "Security", "-framework", "SystemConfiguration", "-framework", "CoreFoundation",
    ]
    if platform == "simulator":
        command.extend([
            "-Xlinker", "-sectcreate", "-Xlinker", "__TEXT", "-Xlinker", "__entitlements",
            "-Xlinker", str(entitlements),
        ])
    command.extend(["-o", str(executable_dir / "agent")])
    subprocess.run(command, check=True, env=build_env, cwd=compile_root)
    if platform == "macos":
        shutil.copy2(compile_root / service, executable_dir / "agent_service")
        subprocess.run(
            ["swiftc", "-O", "-target", swift_target, "-module-cache-path", str(module_cache),
             *map(str, helper_source_list), "-o", str(executable_dir / "desktop_service")],
            check=True, env=build_env, cwd=compile_root,
        )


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
        ("agent_service", "com.iamnoah.agent"),
    ]:
        subprocess.run(command + ["--identifier", identifier, str(executable_dir / filename)], check=True)
    subprocess.run(command + [str(app_dir)], check=True)


def notarize(app_dir, *, profile):
    archive = app_dir.parent / "Agent.zip"
    subprocess.run(["ditto", "-c", "-k", "--keepParent", str(app_dir), str(archive)], check=True)
    subprocess.run(
        ["xcrun", "notarytool", "submit", str(archive), "--keychain-profile", profile, "--wait"],
        check=True,
    )
    subprocess.run(["xcrun", "stapler", "staple", str(app_dir)], check=True)
    subprocess.run(["xcrun", "stapler", "validate", str(app_dir)], check=True)
    subprocess.run(["spctl", "--assess", "--type", "execute", str(app_dir)], check=True)


def publish_dist(app_dir, *, repo_dir):
    dist_dir = repo_dir / "dist"
    dist_dir.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="build.", dir=dist_dir) as stage:
        staged_app = pathlib.Path(stage) / "Agent.app"
        subprocess.run(["ditto", str(app_dir), str(staged_app)], check=True)
        destination = dist_dir / "Agent.app"
        if destination.exists():
            shutil.rmtree(destination)
        staged_app.rename(destination)
    print(destination, flush=True)


if __name__ == "__main__":
    main()
