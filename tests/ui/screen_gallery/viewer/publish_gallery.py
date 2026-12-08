"""Publish the latest complete Mac and iPhone report at a stable review path."""

import ctypes
import errno
import os
from pathlib import Path
import subprocess
import sys
import tempfile

import merge_gallery


def publish(destination, platform_dirs):
    for directory in platform_dirs:
        report = directory / "report.js"
        if not report.is_file():
            raise FileNotFoundError(report)

    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=platform_dirs[0].parent) as temporary:
        prepared = Path(temporary) / "gallery"
        merge_gallery.merge_gallery(prepared, platform_dirs)
        build = Path(__file__).with_name("build.sh")
        subprocess.run(["bash", build, prepared], check=True)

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

    print(f"Gallery: {destination / 'index.html'}")


if __name__ == "__main__":
    repo = Path(__file__).resolve().parents[4]
    mac, iphone = map(Path, sys.argv[1:])
    publish(repo / ".scratch/gallery", platform_dirs=[mac, iphone])
