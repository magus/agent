"""Copy the signed app into the VM input before another build can replace it."""

import pathlib
import subprocess
import sys

repo = pathlib.Path(__file__).resolve().parents[3]
sys.path.insert(0, str(repo / "packaging/apple"))
import build_app


if __name__ == "__main__":
    platform, destination = sys.argv[1:]
    with build_app.signed_app(platform) as app:
        subprocess.run(["ditto", app, destination], check=True)
