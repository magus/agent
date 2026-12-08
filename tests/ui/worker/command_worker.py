"""Run local commands on the background tests desktop."""

import argparse
import ctypes
import fcntl
import json
import os
import pwd
import select
import shutil
import signal
import socket
import subprocess
import sys
from pathlib import Path

import scratch_directory


def serve(queue):
    tests_uid = pwd.getpwnam("tests").pw_uid
    owner = queue.stat().st_uid
    if os.getuid() != tests_uid or owner == tests_uid:
        raise RuntimeError("Start the worker as tests from the submitting account's checkout.")

    check = queue / "require_background_desktop"
    subprocess.run([check], check=True)
    address = str(queue / "listener" / "command.sock")
    with (queue / "listener" / "worker.lock").open("a") as lock, socket.socket(socket.AF_UNIX) as server:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if Path(address).exists():
            if worker_running(queue):
                raise RuntimeError("A command worker is already running.")
            os.unlink(address)
        server.bind(address)
        try:
            os.chmod(address, 0o666)
            server.listen()
            print("Ready for local test commands", flush=True)
            while True:
                connection, _ = server.accept()
                with connection:
                    if peer_uid(connection) != owner:
                        continue
                    try:
                        run_job(connection, queue, check, tests_uid)
                    except (ValueError, KeyError, TypeError, RuntimeError, OSError) as error:
                        print(f"Job failed: {error}", file=sys.stderr, flush=True)
                        try:
                            connection.sendall(b"1\n")
                        except OSError:
                            pass
        finally:
            os.unlink(address)


def peer_uid(connection):
    uid = ctypes.c_uint()
    gid = ctypes.c_uint()
    libc = ctypes.CDLL(None, use_errno=True)
    result = libc.getpeereid(connection.fileno(), ctypes.byref(uid), ctypes.byref(gid))
    if result != 0:
        raise OSError(ctypes.get_errno(), "getpeereid failed")
    return uid.value


def run_job(connection, queue, check, tests_uid):
    with connection.makefile("rb") as stream:
        line = stream.readline(1024 * 1024)
    if not line:
        return
    request = json.loads(line)
    job = Path(request["job"])
    if job.parent != queue or not job.name.startswith("job."):
        raise ValueError("Invalid job directory")

    with (job / "stdout").open("wb") as stdout, (job / "stderr").open("wb") as stderr:
        guard = subprocess.run([check], stdout=stdout, stderr=stderr)
        if guard.returncode:
            connection.sendall(f"{guard.returncode}\n".encode())
            return
        disconnected, _, _ = select.select([connection], [], [], 0)
        if disconnected:
            return

        try:
            process = subprocess.Popen(
                request["argv"],
                cwd=request["cwd"],
                stdin=subprocess.DEVNULL,
                stdout=stdout,
                stderr=stderr,
                start_new_session=True,
            )
        except OSError as error:
            stderr.write(f"{error}\n".encode())
            stderr.flush()
            connection.sendall(b"127\n")
            return

        try:
            while process.poll() is None:
                disconnected, _, _ = select.select([connection], [], [], 0.25)
                if disconnected or os.stat("/dev/console").st_uid == tests_uid:
                    stderr.write(b"Canceled: client disconnected or the tests desktop became active.\n")
                    raise RuntimeError("Canceled worker job")
        except BaseException:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
            raise
    connection.sendall(f"{process.returncode}\n".encode())


def worker_running(queue):
    with socket.socket(socket.AF_UNIX) as connection:
        try:
            connection.connect(str(queue / "listener" / "command.sock"))
        except (FileNotFoundError, ConnectionRefusedError):
            return False
        if peer_uid(connection) != pwd.getpwnam("tests").pw_uid:
            raise RuntimeError("Unexpected owner of the worker socket.")
        return True


def submit(queue, argv):
    scratch = queue.parents[1] / ".scratch"
    job = scratch_directory.create(scratch, label="worker-job")
    # The listener accepts job tickets inside its queue. Logs live in the dated scratch folder.
    ticket = queue / f"job.{job.name}"
    ticket.symlink_to(job, target_is_directory=True)
    try:
        status = submit_job(queue, argv=argv, job=job, ticket=ticket)
    finally:
        ticket.unlink()
    if status == 0:
        shutil.rmtree(job)
    return status


def submit_job(queue, *, argv, job, ticket):
    subprocess.run(["chmod", "+a", "tests allow search,add_file,readattr", job], check=True)
    for name in ["stdout", "stderr"]:
        path = job / name
        path.touch(mode=0o600)
        subprocess.run(["chmod", "+a", "tests allow read,write,append,readattr,writeattr", path], check=True)

    print(f"Job logs: {job}", file=sys.stderr)
    request = {"job": str(ticket), "cwd": os.getcwd(), "argv": argv}
    with socket.socket(socket.AF_UNIX) as connection:
        connection.connect(str(queue / "listener" / "command.sock"))
        if peer_uid(connection) != pwd.getpwnam("tests").pw_uid:
            raise RuntimeError("Unexpected owner of the worker socket.")
        connection.sendall(json.dumps(request).encode() + b"\n")
        with connection.makefile("rb") as stream:
            status = int(stream.readline())

    for name, output in [("stdout", sys.stdout.buffer), ("stderr", sys.stderr.buffer)]:
        with (job / name).open("rb") as stream:
            shutil.copyfileobj(stream, output)
    return status if status >= 0 else 128 - status


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--serve", action="store_true")
    parser.add_argument("--ready", action="store_true")
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[3]
    queue = repo / ".build" / "desktop-worker"
    if args.serve:
        serve(queue)
    elif args.ready:
        sys.exit(0 if worker_running(queue) else 1)
    elif args.command:
        sys.exit(submit(queue, args.command))
    else:
        parser.error("Pass a command and its arguments")
