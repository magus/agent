"""Combine the two platform reports from one split run."""

import json
import shutil
import sys
from pathlib import Path


def merge_gallery(output, platform_dirs):
    output.mkdir()
    sections = None
    captures = {}
    for platform_dir in platform_dirs:
        report_file = platform_dir / "report.js"
        if not report_file.is_file():
            continue
        script = report_file.read_text()
        report = json.loads(script.removeprefix("window.gallery_report = ").removesuffix(";"))
        if sections is None:
            sections = report["sections"]
        if sections != report["sections"]:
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
                destination = output / relative
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(source, destination)
                metadata = source.with_suffix(".json")
                if field == "diff" and metadata.is_file():
                    if metadata.is_symlink():
                        raise ValueError(f"Unexpected metadata link: {metadata}")
                    shutil.copyfile(metadata, destination.with_suffix(".json"))

    if sections is None:
        raise ValueError("Neither platform produced a gallery")
    data = json.dumps({"sections": sections, "captures": captures}, separators=(",", ":"))
    (output / "report.js").write_text(f"window.gallery_report = {data};")
    print(f"Gallery contains {len(captures)} captures")


if __name__ == "__main__":
    merge_gallery(Path(sys.argv[1]), [Path(arg) for arg in sys.argv[2:]])
