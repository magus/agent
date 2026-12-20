"""Copy the signed app into the VM input before another build can replace it."""

import pathlib
import plistlib
import shutil
import subprocess
import sys

repo = pathlib.Path(__file__).resolve().parents[3]
sys.path.insert(0, str(repo / "packaging/apple"))
import build_app


def deployment_builds(directory):
    # Exercise the same signed copy that the deployment command requests.
    builder = repo / "packaging/macos/app.sh"
    candidate = directory / "Agent.app"
    distribution = directory / "distribution/Agent.app"
    subprocess.run([builder, "--copy-to", candidate], check=True)
    subprocess.run([builder, "--distribution", "--copy-to", distribution], check=True)

    # Keep the signing key on the host. Give the previous build a distinct signed version.
    previous = directory / "previous/Agent.app"
    shutil.copytree(candidate, previous)

    plist = previous / "Contents/Info.plist"
    with plist.open("rb") as source:
        info = plistlib.load(source)

    info["CFBundleVersion"] = "0.0.1"
    with plist.open("wb") as destination:
        plistlib.dump(info, destination)

    identity = build_app.mac_identity()
    build_app.sign_mac(previous, executable_dir=previous / "Contents/MacOS", identity=identity)


if __name__ == "__main__":
    platform, destination = sys.argv[1:]
    if platform == "mac-update":
        deployment_builds(pathlib.Path(destination))
    else:
        with build_app.signed_app(platform) as app:
            subprocess.run(["ditto", app, destination], check=True)
