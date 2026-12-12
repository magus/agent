"""Compile the Mac UI driver and its named gallery cases."""

from pathlib import Path
import subprocess
import sys


def build_driver(output: Path) -> None:
    source_dir = Path(__file__).resolve().parent
    case_files = sorted((source_dir / "cases").glob("*.swift"))
    entries = []
    for path in case_files:
        name = path.stem
        entries.append(f'    "{name}": {name},')

    # Each entry refers to a Swift function. A missing or misspelled function fails compilation.
    registry = output.parent / "gallery_cases.swift"
    registry.write_text(
        "import Foundation\n\n"
        "let gallery_cases: [String: @MainActor (URL) async throws -> Void] = [\n"
        + "\n".join(entries)
        + "\n]\n"
    )

    support_files = sorted((source_dir / "support").glob("*.swift"))
    sources = [source_dir / "UIDriver.swift", *support_files, *case_files]
    subprocess.run(["swiftc", *sources, registry, "-o", output], check=True)


if __name__ == "__main__":
    build_driver(Path(sys.argv[1]))
