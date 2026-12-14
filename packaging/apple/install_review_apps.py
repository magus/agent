"""Build, install, and verify Agent on both manual review targets."""

from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

import build_app


def main():
    repo_dir = Path(__file__).resolve().parents[2]

    def prepare(platform):
        subprocess.run([sys.executable, build_app.__file__, platform], cwd=repo_dir, check=True)

    with ThreadPoolExecutor(max_workers=1) as pool:
        simulator_build = pool.submit(prepare, "simulator")
        prepare("macos")
        simulator_build.result()

    native_dir = repo_dir / ".build/native"
    mac_app = native_dir / "macos/Agent.app"
    simulator_app = native_dir / "simulator/Agent.app"
    mac_signature = signature(mac_app)
    simulator_signature = signature(simulator_app)

    device_list = json.loads(simctl("list", "devices", "available", "--json"))["devices"]
    manual_list = [
        device for group in device_list.values() for device in group
        if device["name"] == "Agent Manual"
    ]
    if len(manual_list) != 1:
        raise RuntimeError("Expected exactly one available simulator named Agent Manual")

    with ThreadPoolExecutor(max_workers=1) as pool:
        simulator_install = pool.submit(
            install_simulator,
            simulator_app,
            device=manual_list[0],
            expected=simulator_signature,
        )
        install_mac(mac_app, repo_dir=repo_dir, expected=mac_signature)
        simulator_install.result()


def install_mac(source, *, repo_dir, expected):
    app = repo_dir / "dist/Agent.app"
    executable = app / "Contents/MacOS/AgentApp"
    helper = executable.with_name("desktop_service")
    installed, _ = build_app.verified_cdhash(app)
    pid = process_for(executable)

    if pid and (installed != expected or not uses_file(pid, executable)):
        os.kill(pid, signal.SIGTERM)
        wait_until(lambda: process_for(executable) != pid, "Mac app to quit")

    if installed != expected:
        build_app.publish_dist(source, repo_dir=repo_dir)
    if signature(app) != expected:
        raise RuntimeError("MacBook app signature differs from the tested build")

    if not process_for(executable):
        subprocess.run(["open", "-g", app], check=True)
    for path in (executable, helper):
        wait_until(lambda: uses_file(process_for(path), path), f"running {path.name} from {app}")

    print(f"MacBook verified: {app} ({expected})", flush=True)


def install_simulator(source, *, device, expected):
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
