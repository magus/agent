"""Create a dated directory for one test run or worker command."""

from datetime import datetime
from pathlib import Path
import sys


def create(scratch, label):
    scratch.mkdir(exist_ok=True)
    stamp = datetime.now().strftime("%Y-%m-%d-%H-%M")
    name = f"{stamp}-{label}"
    number = 1
    while True:
        path = scratch / (name if number == 1 else f"{name}-{number:03d}")
        try:
            path.mkdir(mode=0o700)
            return path
        except FileExistsError:
            number += 1


if __name__ == "__main__":
    print(create(Path(sys.argv[1]), label=sys.argv[2]))
