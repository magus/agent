"""Build, install, and verify Agent on both manual review targets."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import signal
import subprocess
import time

import build_app


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--debug", action="store_true", help="Include the debug overlay.")
    args = parser.parse_args()
    os.chdir(build_app.REPO_DIR)

    device_list = json.loads(simctl("list", "devices", "available", "--json"))["devices"]
    manual_list = [
        device for group in device_list.values() for device in group
        if device["name"] == "Agent Manual"
    ]
    if len(manual_list) != 1:
        raise RuntimeError("Expected exactly one available simulator named Agent Manual")

    def update_simulator():
        with build_app.signed_app("simulator", debug=args.debug) as app:
            install_simulator(app, device=manual_list[0])

    with ThreadPoolExecutor(max_workers=1) as pool:
        simulator_install = pool.submit(update_simulator)
        with build_app.signed_app("macos", debug=args.debug) as app:
            install_mac(app)
        simulator_install.result()


def install_mac(app):
    expected = signature(app)
    executable = app / "Contents/MacOS/AgentApp"
    helper = executable.with_name("desktop_service")
    pid = process_for(executable)

    if pid and not uses_file(pid, executable):
        os.kill(pid, signal.SIGTERM)
        wait_until(lambda: process_for(executable) != pid, "Mac app to quit")

    if not process_for(executable):
        subprocess.run(["open", "-g", app], check=True)
    for path in (executable, helper):
        wait_until(lambda: uses_file(process_for(path), path), f"running {path.name} from {app}")

    print(f"MacBook verified: {app} ({expected})", flush=True)


def install_simulator(source, *, device):
    expected = signature(source)
    udid = device["udid"]
    bundle_id = "com.iamnoah.agent"
    if device["state"] != "Booted":
        simctl("bootstatus", udid, "-b")

    def container():
        return Path(simctl("get_app_container", udid, bundle_id, "app"))

    try:
        installed, _ = build_app.verified_cdhash(container())
    except subprocess.CalledProcessError:
        installed = None

    if installed != expected:
        simctl("install", udid, source)
    app = container()
    if signature(app) != expected:
        raise RuntimeError("Agent Manual app signature differs from the tested build")

    executable = app / "agent"
    launch = simctl("launch", udid, bundle_id)
    pid = int(launch.rsplit(": ", 1)[1])
    if not uses_file(pid, executable):
        launch = simctl("launch", "--terminate-running-process", udid, bundle_id)
        pid = int(launch.rsplit(": ", 1)[1])
    wait_until(lambda: uses_file(pid, executable), "Agent Manual to run the installed executable")
    print(f"Agent Manual verified: {udid} ({expected})", flush=True)


def simctl(*args):
    return subprocess.check_output(["xcrun", "simctl", *args], text=True).strip()


def signature(app):
    value, diagnostic = build_app.verified_cdhash(app)
    if diagnostic:
        raise RuntimeError(diagnostic)
    return value


def process_for(executable):
    rows = subprocess.check_output(["ps", "-U", str(os.getuid()), "-o", "pid=,comm="], text=True)
    for row in rows.splitlines():
        pid, command = row.split(maxsplit=1)
        if command == str(executable):
            return int(pid)
    return None


def uses_file(pid, executable):
    if not pid:
        return False

    # A running process can still map the previous executable at the same path.
    result = subprocess.run(
        ["lsof", "-a", "-p", str(pid), "-d", "txt", "-F", "fin"],
        capture_output=True,
        text=True,
    )
    inode_field = f"i{executable.stat().st_ino}"
    for entry in result.stdout.split("\nftxt\n")[1:]:
        fields = entry.splitlines()
        if inode_field in fields and f"n{executable}" in fields:
            return True
    return False


def wait_until(predicate, description):
    deadline = time.monotonic() + 15
    while not predicate():
        if time.monotonic() >= deadline:
            raise RuntimeError(f"Timed out waiting for {description}")
        time.sleep(0.2)


if __name__ == "__main__":
    main()
