"""Publish and check the Mac and iPhone screen gallery."""

import argparse
import ctypes
import errno
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

REPO = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO / "packaging/apple"))
import build_inputs


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    current_gallery = REPO / ".scratch/gallery"

    check = commands.add_parser("check", help="Check captures before sharing them")
    check.add_argument("directory", nargs="?", type=Path, default=current_gallery)
    source = commands.add_parser("source-id", help="Identify the app and capture files")
    source.add_argument("--suite", action="store_true", help="Also include the full test suite")

    publish = commands.add_parser("publish", help="Build the gallery from two platform reports")
    publish.add_argument("mac", type=Path)
    publish.add_argument("iphone", type=Path)
    publish.add_argument("--failed", action="store_true", help="A test failed. Keep the gallery with its run")
    publish.add_argument("--check-only", action="store_true", help="Skip publication on intermediate passes")

    args = parser.parse_args()
    match args.command:
        case "check":
            check_gallery(args.directory, repo=REPO)
            print(f"Gallery captures are current: {args.directory / 'index.html'}")
        case "source-id":
            print(source_fingerprint(REPO, suite=args.suite))
        case "publish":
            publish_gallery(
                current_gallery,
                platform_dirs=[args.mac, args.iphone],
                repo=REPO,
                failed=args.failed,
                check_only=args.check_only,
            )
        case _:
            parser.error(f"Unknown command: {args.command}")


def check_gallery(directory, *, repo):
    report = read_report(directory)
    recorded = report.get("source_fingerprint")
    if not recorded:
        raise ValueError("Gallery has no record of the source used for capture. Run tests/run.sh to capture it again.")
    if recorded != source_fingerprint(repo):
        raise ValueError("Gallery captures are stale. Run tests/run.sh to capture them again.")


def publish_gallery(destination, platform_dirs, *, repo, failed=False, check_only=False):
    available_dirs = []
    for directory in platform_dirs:
        report = directory / "report.json"
        if report.is_file() and report.stat().st_size:
            available_dirs.append(directory)
    if not available_dirs:
        raise ValueError("Neither platform produced a gallery report.")

    run_dir = available_dirs[0].parent
    with tempfile.TemporaryDirectory(dir=run_dir) as temporary:
        prepared = Path(temporary) / "gallery"
        complete, review_count = merge_gallery(prepared, platform_dirs=available_dirs)
        failed = failed or not complete or len(available_dirs) != 2
        if failed:
            failed_gallery = run_dir / "gallery"
            if failed_gallery.resolve() == destination.resolve():
                failed_gallery = run_dir / "failed-gallery"
            destination = failed_gallery
        elif check_only and not review_count:
            check_gallery(prepared, repo=repo)
            return

        build = Path(__file__).parent / "viewer/build.sh"
        subprocess.run(["bash", build, prepared], check=True)

        check_gallery(prepared, repo=repo)

        destination.parent.mkdir(parents=True, exist_ok=True)
        try:
            prepared.rename(destination)
        except OSError as error:
            if error.errno not in (errno.EEXIST, errno.ENOTEMPTY) or not destination.is_dir():
                raise

            # Atomically exchange the new and previous gallery directories on macOS.
            rename_swap = 2
            libc = ctypes.CDLL(None, use_errno=True)
            status = libc.renamex_np(os.fsencode(prepared), os.fsencode(destination), rename_swap)
            if status != 0:
                code = ctypes.get_errno()
                raise OSError(code, os.strerror(code), destination)

    if failed:
        raise ValueError(f"Current gallery unchanged. Failed run: {destination / 'index.html'}")
    print(f"Gallery: {destination / 'index.html'}")
    if review_count:
        # The suite passes once these have approved references.
        raise ValueError(f"New or changed captures to review: {review_count}")


def merge_gallery(output, *, platform_dirs):
    output.mkdir()
    sections = None
    captures = {}
    source_fingerprint = None
    for platform_dir in platform_dirs:
        report = json.loads((platform_dir / "report.json").read_text())
        if sections is None:
            sections = report["sections"]
            mac_only = report["mac_only"]
            iphone_only = report["iphone_only"]
            source_fingerprint = report.get("source_fingerprint")
        if source_fingerprint != report.get("source_fingerprint"):
            raise ValueError("Gallery captures come from different builds. Run tests/run.sh again.")
        if sections != report["sections"] or mac_only != report["mac_only"] or iphone_only != report["iphone_only"]:
            raise ValueError("Gallery sections differ between platforms")

        for capture_id, capture in report["captures"].items():
            if capture_id in captures:
                raise ValueError(f"Both groups reported {capture_id}")
            captures[capture_id] = capture
            for field in ["reference", "current", "diff"]:
                image = capture[field]
                if image is None:
                    continue
                relative = Path(image if field == "diff" else image["path"])
                if relative.is_absolute() or ".." in relative.parts:
                    raise ValueError(f"Invalid gallery image path: {relative}")
                source = platform_dir / relative
                if not source.resolve().is_relative_to(platform_dir.resolve()):
                    raise ValueError(f"Image outside platform directory: {relative}")
                if not source.is_file():
                    capture[field] = None
                    if field == "current":
                        capture["status"] = "missing_capture"
                    elif capture["status"] == "matched":
                        capture["status"] = "difference"
                    continue
                destination = output / relative
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(source, destination)
                digest = hashlib.sha256(destination.read_bytes()).hexdigest()[:16]
                image_url = f"{relative}?v={digest}"
                if field == "diff":
                    capture[field] = image_url
                else:
                    image["path"] = image_url
                metadata = source.with_suffix(".json")
                if field == "diff" and metadata.is_file():
                    if metadata.is_symlink():
                        raise ValueError(f"Unexpected metadata link: {metadata}")
                    shutil.copyfile(metadata, destination.with_suffix(".json"))

    # A process can stop between captures, leaving a readable but incomplete report.
    expected = set()
    for platform, key in expected_captures(sections, mac_only=mac_only, iphone_only=iphone_only):
        capture_id = f"{platform}/{key}"
        expected.add(capture_id)
        if capture_id not in captures:
            captures[capture_id] = {
                "platform": platform,
                "key": key,
                "status": "missing_capture",
                "current": None,
                "reference": None,
                "diff": None,
                "summary": None,
            }

    report = {"sections": sections, "captures": captures, "source_fingerprint": source_fingerprint}
    data = json.dumps(report, separators=(",", ":"))
    (output / "report.js").write_text(f"window.gallery_report = {data};")
    print(f"Gallery contains {len(captures)} captures")
    complete = bool(expected) and captures.keys() == expected and all(
        capture["current"] for capture in captures.values()
    )
    review_count = sum(
        capture["status"] != "matched" or not capture["reference"]
        for capture in captures.values()
    )
    return complete, review_count


def expected_captures(sections, *, mac_only, iphone_only):
    for _, flow_list in sections:
        for name, _, column_list in flow_list:
            for column in column_list:
                for key, _, _ in column:
                    if key not in iphone_only:
                        yield "macos", key
                    if name not in mac_only:
                        yield "iphone", key


def read_report(directory):
    script = (directory / "report.js").read_text()
    return json.loads(script.removeprefix("window.gallery_report = ").removesuffix(";"))


def source_fingerprint(repo, *, suite=False):
    # Git lists source paths, including new files. Hash their working contents.
    path_list = ["Cargo.toml", "Cargo.lock", "src", "assets", "packaging"]
    if suite:
        path_list.append("tests")
    else:
        path_list.extend([
            "tests/apple", "tests/core", "tests/ui/UITests.xcodeproj",
            "tests/ui/screen_gallery", "tests/ui/vm",
            ":(exclude)tests/ui/screen_gallery/gallery.py",
            ":(exclude)tests/ui/screen_gallery/gallery_test.rs",
            ":(exclude)tests/ui/screen_gallery/viewer",
        ])
    path_list.extend([
        ":(exclude)**/__pycache__/**", ":(exclude)**/.DS_Store", ":(exclude,glob)**/README.md",
    ])
    output = subprocess.check_output(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", *path_list],
        cwd=repo,
    )
    file_list = []
    for raw_path in output.split(b"\0"):
        if raw_path:
            path = repo / os.fsdecode(raw_path)
            if path.is_file():
                file_list.append(path)

    return build_inputs.fingerprint(file_list, root=repo)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
