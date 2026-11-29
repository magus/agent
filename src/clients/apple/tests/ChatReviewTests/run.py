"""Run the production chat views against a local bridge fixture."""

import argparse
import os
import pathlib
import plistlib
import shutil
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=["macos", "simulator"])
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parents[5]
    build_dir = root / ".build"
    build_dir.mkdir(exist_ok=True)

    subprocess.run(["npm", "--prefix", "assets/markdown", "run", "build"], cwd=root, check=True)

    with tempfile.TemporaryDirectory(dir=build_dir) as stage:
        app = pathlib.Path(stage) / "ChatReviewTests.app"
        build_app(root=root, platform=args.platform, app=app)

        match args.platform:
            case "macos":
                test_home = pathlib.Path(stage) / "test-home"
                test_home.mkdir()
                environment = os.environ | {"CFFIXED_USER_HOME": str(test_home)}
                executable = app / "Contents/MacOS/ChatReviewTests"
                for options, expected in [
                    ([], "Layout passed:"),
                    (["--answer-buttons"], "Visible text passed: Selection received"),
                    (["--rename-peer"], "Renamed the registered device"),
                    (["--copy-receipt"], "Visible text passed: SHA-256 verified"),
                    (["--permission-button"], "Chat button opened Desktop Permissions"),
                    (["--long-history"], "Long history opened"),
                    (["--startup-error"], "Startup failure showed retry and hid diagnostic"),
                    (["--switch-service"], "Closed both JSON windows after switching services"),
                    (["--conversation-error"], "Visible text passed: Couldn’t stop the response."),
                    (["--chat-error"], "Visible text passed: Couldn’t load conversations."),
                    (["--connection-error"], "Visible text passed: Service fixture is offline"),
                    (["--find"], "Find reopened chat and typed into Search titles"),
                ]:
                    run_check([executable, *options], expected=expected, environment=environment)
            case "simulator":
                run_simulator_test(app)
            case _:
                raise ValueError(args.platform)


def build_app(*, root, platform, app):
    apple = root / "src/clients/apple"
    tests = apple / "tests/ChatReviewTests"
    source_list = sorted((apple / "shared").glob("*/*.swift"))
    match platform:
        case "macos":
            sdk = "macosx"
            target = "arm64-apple-macosx15.0"
            bundle_dir = app / "Contents"
            resource_dir = bundle_dir / "Resources"
            executable_dir = bundle_dir / "MacOS"
            template = root / "packaging/macos/Agent.app.template/Contents/Info.plist"
            source_list.extend([
                apple / "macos/ComposerTextInput.swift",
                apple / "macos/AgentCommands.swift",
                apple / "macos/CloseOnServiceChange.swift",
                apple / "macos/DesktopRestartDelay.swift",
                apple / "macos/DesktopSetup.swift",
                apple / "macos/DesktopPermissions.swift",
                apple / "macos/DesktopPermissionsView.swift",
                tests / "DesktopRestartDelayTests.swift",
                tests / "FindAfterClose.swift",
                tests / "RenameDeviceTests.swift",
            ])
        case "simulator":
            sdk = "iphonesimulator"
            target = "arm64-apple-ios18.0-simulator"
            bundle_dir = resource_dir = executable_dir = app
            template = root / "packaging/apple/Info.plist"
        case _:
            raise ValueError(platform)

    executable_dir.mkdir(parents=True)
    markdown_dir = resource_dir / "markdown"
    markdown_dir.mkdir(parents=True)
    info = plistlib.loads(template.read_bytes())
    info.update(
        CFBundleName="ChatReviewTests",
        CFBundleExecutable="ChatReviewTests",
        CFBundleShortVersionString="1.0",
        CFBundleVersion="1",
    )
    if platform == "simulator":
        info["CFBundleSupportedPlatforms"] = ["iPhoneSimulator"]

    plist_path = bundle_dir / "Info.plist"
    plist_path.write_bytes(plistlib.dumps(info))
    for filename in ["index.html", "style.css"]:
        shutil.copy2(root / "assets/markdown" / filename, markdown_dir)
    shutil.copy2(root / ".build/markdown/renderer.js", markdown_dir)
    shutil.copy2(tests / "checkLayout.js", resource_dir)

    source_list.append(tests / "ChatReviewTests.swift")
    subprocess.run(
        [
            "xcrun", "--sdk", sdk, "swiftc", "-parse-as-library", "-swift-version", "5",
            "-module-cache-path", root / ".build/module-cache", "-target", target,
            "-import-objc-header", apple / "shared/bridge/AgentBridge.h",
            *source_list, "-o", executable_dir / "ChatReviewTests",
        ],
        check=True,
    )
    subprocess.run(["codesign", "--force", "--sign", "-", app], check=True)


def run_simulator_test(app):
    simulator = subprocess.check_output([
        "xcrun", "simctl", "create", "Agent UI tests", "com.apple.CoreSimulator.SimDeviceType.iPhone-17e",
    ], text=True).strip()
    try:
        subprocess.run(["xcrun", "simctl", "boot", simulator], check=True)
        subprocess.run(["xcrun", "simctl", "bootstatus", simulator, "-b"], check=True)
        subprocess.run(["xcrun", "simctl", "install", simulator, app], check=True)
        run_check(
            ["xcrun", "simctl", "launch", "--console", simulator, "com.iamnoah.agent"],
            expected="Layout passed:",
        )
    finally:
        subprocess.run(["xcrun", "simctl", "delete", simulator], check=True)


def run_check(command, *, expected, environment=None):
    result = subprocess.run(command, capture_output=True, text=True, timeout=45, env=environment)
    print(result.stdout, end="")
    print(result.stderr, end="")
    result.check_returncode()
    if expected not in result.stdout:
        raise RuntimeError(f"Test ended before reporting {expected!r}")


if __name__ == "__main__":
    main()
