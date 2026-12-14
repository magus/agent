"""
Keep the MacBook usable while the VM, builds and tests share its resources.

Check how quickly WindowServer returns the IDs of visible windows. If a query
takes longer than 350 ms, refuse to start the suite or stop its process group
so the builds and test workers stop too.
"""

import ctypes
import os
import signal
import subprocess
import sys
import threading
import time


def main(command):
    probe = DesktopResponsiveness()
    if not probe.responds():
        print("WindowServer exceeded 350 ms before starting the suite.", file=sys.stderr)
        return os.EX_TEMPFAIL

    process = subprocess.Popen(command, start_new_session=True)
    peak = 0.0
    try:
        while process.poll() is None:
            start = time.monotonic()
            if not probe.responds():
                print("WindowServer exceeded 350 ms during the suite.", file=sys.stderr)
                return os.EX_TEMPFAIL
            peak = max(peak, time.monotonic() - start)
            try:
                process.wait(timeout=0.45)
            except subprocess.TimeoutExpired:
                pass
        return process.returncode
    finally:
        if process.poll() is None:
            os.killpg(process.pid, signal.SIGTERM)
            try:
                process.wait(timeout=15)
            except subprocess.TimeoutExpired:
                pass
            # A worker can outlive the shell that started it.
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            process.wait()
        print(f"Peak completed host window query: {peak * 1000:.1f} ms", flush=True)


class DesktopResponsiveness:
    def __init__(self):
        graphics = ctypes.CDLL("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")
        self.window_ids = graphics.CGWindowListCreate
        self.window_ids.argtypes = [ctypes.c_uint32, ctypes.c_uint32]
        self.window_ids.restype = ctypes.c_void_p

        foundation = ctypes.CDLL("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation")
        self.release = foundation.CFRelease
        self.release.argtypes = [ctypes.c_void_p]
        self.release.restype = None

    def responds(self):
        completed = threading.Event()

        def request_window_ids():
            # On-screen IDs only. This does not read window titles or capture pixels.
            window_list = self.window_ids(1, 0)
            if window_list:
                self.release(window_list)
                completed.set()

        # The native call can block for seconds. The caller must be able to cancel the job meanwhile.
        start = time.monotonic()
        threading.Thread(target=request_window_ids, daemon=True).start()
        return completed.wait(timeout=0.35) and time.monotonic() - start <= 0.35


def stop(signum, _frame):
    raise SystemExit(128 + signum)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, stop)
    sys.exit(main(sys.argv[1:]))
