import pathlib
import subprocess
import tempfile

import build_inputs


def render_icon():
    repo_dir = pathlib.Path(__file__).resolve().parents[2]
    version = "0.45.1"
    tool_dir = repo_dir / ".build/tools" / f"resvg-{version}"
    executable = tool_dir / "bin/resvg"
    if not executable.exists():
        subprocess.run(
            [
                "cargo", "install", "resvg", "--version", version, "--locked",
                "--root", str(tool_dir),
            ],
            check=True,
        )

    asset_dir = repo_dir / "assets/Agent.icon/Assets"
    source = asset_dir / "agent-icon-square.svg"
    destination = source.with_suffix(".png")
    stamp = tool_dir / "icon.sha256"
    recipe = build_inputs.fingerprint([executable, pathlib.Path(__file__)])
    key = build_inputs.fingerprint([source], root=asset_dir, settings=recipe)
    if destination.is_file() and build_inputs.matches(stamp, key + build_inputs.fingerprint([destination])):
        return

    with tempfile.TemporaryDirectory(dir=tool_dir) as stage:
        stage = pathlib.Path(stage)
        snapshot = stage / source.name
        snapshot.write_bytes(source.read_bytes())
        key = build_inputs.fingerprint([snapshot], root=stage, settings=recipe)
        rendered = stage / destination.name
        subprocess.run(
            [str(executable), "--width", "1024", "--skip-system-fonts", str(snapshot), str(rendered)],
            check=True,
        )
        rendered.replace(destination)
        stamp.write_text(key + build_inputs.fingerprint([destination]))
    print("Built shared icon", flush=True)


if __name__ == "__main__":
    root = pathlib.Path(__file__).resolve().parents[2]
    with build_inputs.build_lock(root / ".build/native/shared"):
        render_icon()
