#!/usr/bin/env python3
"""Point an Atlas instance at a verified runtime directory in one atomic rename."""

import os
import sys
import tempfile
from pathlib import Path


def activate(state, candidate):
    if (
        candidate.parent != state or not candidate.name.startswith(".runtime-")
        or not (candidate / "compose.yml").is_file() or not (candidate / "runtime.env").is_file()
    ):
        raise SystemExit("Cấu hình candidate không hợp lệ.")
    with tempfile.TemporaryDirectory(prefix=".activate-", dir=state) as temporary:
        pointer = Path(temporary) / "current"
        pointer.symlink_to(candidate.name, target_is_directory=True)
        os.replace(pointer, state / "current")


if __name__ == "__main__":
    os.umask(0o077)
    if len(sys.argv) != 3:
        raise SystemExit("Cách chạy: activate.py <state> <candidate>")
    activate(Path(sys.argv[1]), Path(sys.argv[2]))
