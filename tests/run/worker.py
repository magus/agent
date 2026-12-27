#!/usr/bin/env python3
"""Stand in for the build, test VM and review installer in the suite tests."""

import hashlib
import json
import os
from pathlib import Path
import sys


def main():
    match Path(sys.argv[0]).name:
        case "cargo":
            if "--no-run" in sys.argv:
                print(json.dumps({
                    "target": {"name": "agent_client"},
                    "profile": {"test": True},
                    "executable": sys.argv[0],
                }))
                return
            if "local:fail" in os.environ["FAILURES"]:
                sys.exit("test result: FAILED")
            print("test result: ok")
        case "host.sh":
            run_vm(Path(sys.argv[2]))
        case "install_review_apps.py":
            with Path("installs").open("a") as stream:
                stream.write("install\n")
            app = Path(".build/native/macos/development/Agent.app/Contents/MacOS/AgentApp")
            app.parent.mkdir(parents=True, exist_ok=True)
            app.write_bytes(b"app")
        case _:
            raise ValueError(sys.argv[0])


def run_vm(directory):
    attempt = directory.parent.name.removeprefix("run-")
    failure_by_attempt = dict(item.split(":") for item in os.environ["FAILURES"].split())
    failure = failure_by_attempt.get(attempt)
    if failure == "startup":
        sys.exit("Tart exited before the VM was ready.")
    if failure == "mount":
        sys.exit("The VM did not mount the gallery inputs before the timeout.")
    if failure == "edit":
        Path("tests/ui/reference.png").write_text("changed")

    (directory / "mac.sha256").write_text(hashlib.sha256(b"app").hexdigest())
    for platform in ["macos", "iphone"]:
        name = "mac" if platform == "macos" else "iphone"
        (directory / f"{name}.log").write_text("Group elapsed: 1s\n")
        if failure == "missing" and platform == "iphone":
            continue
        output = directory / name
        output.mkdir()
        write_report(output, platform=platform, failure=failure)
        if failure not in ["assertion", "partial"]:
            (output / "passed").touch()

    if failure == "assertion":
        sys.exit("XCTAssertTrue failed")
    if failure in ["new", "difference"]:
        sys.exit("Snapshot comparison failed")


def write_report(output, *, platform, failure):
    key = "agent/welcome/initial"
    column = [[key, "Welcome", ""]]
    capture = {
        "platform": platform,
        "key": key,
        "status": "matched",
        "current": {"path": f"{key}/{platform}.png"},
        "reference": {"path": f"{key}/{platform}.reference.png"},
        "diff": None,
    }
    (output / key).mkdir(parents=True)
    for field in ["current", "reference"]:
        (output / capture[field]["path"]).write_bytes(b"screen")
    if failure == "missing_file" and platform == "iphone":
        (output / capture["current"]["path"]).unlink()
    if failure in ["new", "difference"] and platform == "iphone":
        capture["status"] = "difference"
        if failure == "new":
            capture["reference"] = None

    report = {
        "sections": [["Agent", [["welcome", "Welcome", [column]]]]],
        "mac_only": [],
        "iphone_only": [],
        "source_fingerprint": os.environ["AGENT_GALLERY_SOURCE_FINGERPRINT"],
        "captures": {f"{platform}/{key}": capture},
    }
    if failure == "partial" and platform == "iphone":
        report["captures"].clear()
    (output / "report.json").write_text(json.dumps(report))


if __name__ == "__main__":
    main()
