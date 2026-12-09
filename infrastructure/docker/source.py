#!/usr/bin/env python3
"""Identify and export the tracked source for an Atlas Quizz image."""

import argparse
import hashlib
import subprocess
from pathlib import Path


BUILD_PATHS = (
    ".cargo",
    ".dockerignore",
    "Cargo.toml",
    "Cargo.lock",
    "build.rs",
    "database",
    "infrastructure/docker/Dockerfile",
    "package.json",
    "package-lock.json",
    "public",
    "resources",
    "rust-toolchain.toml",
    "src",
    "tsconfig.json",
    "vite.config.ts",
)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("revision")
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--archive", type=Path)
    args = parser.parse_args()
    git = ["git", "-C", args.repo]
    if args.archive is not None:
        subprocess.run(
            git + ["archive", "--format=tar.gz", "--output", args.archive, args.revision, "--", *BUILD_PATHS],
            check=True,
        )
    else:
        tree = subprocess.check_output(
            git + ["ls-tree", "-r", "-z", "--full-tree", args.revision, "--", *BUILD_PATHS]
        )
        if not tree:
            raise SystemExit("Không tìm thấy mã nguồn build trong commit.")
        print(hashlib.sha256(tree).hexdigest())


if __name__ == "__main__":
    main()
