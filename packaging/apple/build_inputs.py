import contextlib
import fcntl
import hashlib
import json
import pathlib


@contextlib.contextmanager
def build_lock(directory):
    directory.mkdir(parents=True, exist_ok=True)
    with (directory / "build.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        yield


def fingerprint(file_list, *, settings=(), root=None):
    files = file_hashes(file_list, root=root)
    encoded = json.dumps([settings, files], sort_keys=True).encode()
    return hashlib.sha256(encoded).hexdigest()


def file_hashes(file_list, *, root=None):
    hash_by_name = {}
    for path in sorted(map(pathlib.Path, file_list)):
        digest = hashlib.sha256()
        with path.open("rb") as source:
            for chunk in iter(lambda: source.read(1024 * 1024), b""):
                digest.update(chunk)
        name = path.relative_to(root) if root else path
        hash_by_name[str(name)] = digest.hexdigest()

    return hash_by_name


def matches(stamp, value):
    return stamp.is_file() and stamp.read_text() == value


def rebuild_reasons(*, stamp, inputs, signature, diagnostic, notarize, command_outputs):
    reasons = []
    if notarize:
        reasons.append("notarization requested")
    if diagnostic:
        reasons.append(diagnostic)

    try:
        receipt = json.loads(stamp.read_bytes())
        previous = receipt["inputs"]
        if not isinstance(previous, dict):
            raise ValueError("invalid inputs")
        if signature and receipt["signature"] != signature:
            reasons.append(f"~ CDHash {receipt['signature']} -> {signature}")
    except FileNotFoundError:
        reasons.append("no build record")
        return reasons
    except (ValueError, KeyError, TypeError):
        reasons.append("invalid build record")
        return reasons

    for name in sorted(previous.keys() | inputs.keys()):
        label = f"{name} returned {command_outputs[name]}" if name in command_outputs else name
        if name not in previous:
            reasons.append(f"+ {label}")
        elif name not in inputs:
            reasons.append(f"- {name}")
        elif inputs[name] != previous[name]:
            reasons.append(f"~ {label}")
    return reasons
