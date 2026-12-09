#!/usr/bin/env python3
"""Move Atlas release bundles and PostgreSQL snapshots without exposing credentials."""

import argparse
import base64
import hashlib
import os
import re
import shutil
import stat
import subprocess
import tarfile
import tempfile
from datetime import datetime, timezone
from pathlib import Path


DATABASE = "atlas_quizz"
SNAPSHOT_DATA = ("database.dump", "app-key")
IMAGE_REF = "image-ref"
POSTGRES_DIR = Path(__file__).resolve().parents[1] / "postgres"


def compose(state, project, runtime_dir=None):
    if runtime_dir is None:
        runtime_dir = state / "current" if (state / "current").is_symlink() else state
    return [
        "docker", "compose", "--project-name", project,
        "--project-directory", state,
        "--file", runtime_dir / "compose.yml", "--env-file", runtime_dir / "runtime.env",
    ]


def checksums(directory):
    lines = []
    names = SNAPSHOT_DATA + ((IMAGE_REF,) if (directory / IMAGE_REF).is_file() else ())
    for name in names:
        with (directory / name).open("rb") as content:
            digest = hashlib.file_digest(content, "sha256").hexdigest()
        lines.append(f"{digest}  {name}\n")
    return "".join(lines)


def validate_app_key(path):
    value = path.read_text(encoding="ascii").strip()
    if not value.startswith("base64:") or len(base64.b64decode(value[7:], validate=True)) != 32:
        raise ValueError("Khóa ứng dụng trong bản sao lưu không hợp lệ.")


def ensure_private_directory(backups):
    backups.mkdir(mode=0o700, exist_ok=True)
    flags = backups.lstat()
    if not stat.S_ISDIR(flags.st_mode) or stat.S_IMODE(flags.st_mode) != 0o700 or flags.st_uid != os.getuid():
        raise ValueError("Thư mục backups phải thuộc người chạy lệnh và có quyền 0700.")


def publish_snapshot(source, output):
    ensure_private_directory(output.parent)
    source.chmod(0o600)
    with source.open("rb") as stream:
        os.fsync(stream.fileno())
    os.link(source, output)
    directory = os.open(output.parent, os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.fsync(directory)
    finally:
        os.close(directory)


def create_snapshot(state, project, backups, pg_backup_script, image):
    validate_app_key(state / "app-key")
    ensure_private_directory(backups)

    container = subprocess.check_output(
        compose(state, project) + ["ps", "--status", "running", "--quiet", "postgres"],
        text=True,
    ).strip()
    if not container:
        raise ValueError("PostgreSQL của instance chưa chạy.")

    with tempfile.TemporaryDirectory(prefix=".snapshot-", dir=backups) as work:
        temporary = Path(work)
        subprocess.run(
            ["bash", pg_backup_script],
            env={
                **os.environ,
                "ATLAS_BACKUP_DIR": work,
                "ATLAS_BACKUP_CONTAINER": container,
                "ATLAS_BACKUP_DATABASE": DATABASE,
            },
            stdout=subprocess.DEVNULL,
            check=True,
        )
        snapshot = next(temporary.glob("*/database.dump")).parent
        (snapshot / "app-key").write_bytes((state / "app-key").read_bytes())
        archive_snapshot(snapshot, temporary, backups, project, image)


def archive_snapshot(snapshot, temporary, backups, prefix, image=None):
    names = SNAPSHOT_DATA
    if image is not None:
        if not re.fullmatch(r"[a-z0-9][a-z0-9.:-]*(/[a-z0-9._-]+)+@sha256:[0-9a-f]{64}", image):
            raise ValueError("Digest image trong bản sao lưu không hợp lệ.")
        (snapshot / IMAGE_REF).write_text(image + "\n", encoding="ascii")
        names += (IMAGE_REF,)
    (snapshot / "SHA256SUMS").write_text(checksums(snapshot), encoding="ascii")
    pending = temporary / "archive.tar.gz"
    with tarfile.open(pending, "w:gz") as archive:
        for name in names + ("SHA256SUMS",):
            archive.add(snapshot / name, arcname=name)
    timestamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    output = backups / f"{prefix}-{timestamp}-{temporary.name.removeprefix('.snapshot-')}.tar.gz"
    publish_snapshot(pending, output)
    print(output)


def export_staging(backups, service_env, destination):
    ensure_private_directory(destination)
    completed = sorted(path for path in backups.iterdir()
                       if re.fullmatch(r"[0-9]{8}T[0-9]{6}Z\.[A-Za-z0-9]+", path.name)
                       and path.is_dir() and not path.is_symlink())
    if not completed:
        raise ValueError("Chưa có bản sao PostgreSQL staging đã hoàn tất.")
    latest = completed[-1]
    keys = [line.split("=", 1)[1].strip() for line in service_env.read_text().splitlines()
            if line.startswith("APP_KEY=")]
    if len(keys) != 1:
        raise ValueError("Tệp cấu hình staging phải chứa một APP_KEY.")

    with tempfile.TemporaryDirectory(prefix=".snapshot-", dir=destination) as workspace:
        temporary = Path(workspace)
        snapshot = temporary / "snapshot"
        snapshot.mkdir(mode=0o700)
        key = snapshot / "app-key"
        key.write_text(keys[0] + "\n", encoding="ascii")
        validate_app_key(key)
        dump = snapshot / "database.dump"
        shutil.copyfile(latest / "database.dump", dump)
        with dump.open("rb") as stream:
            expected = f"{hashlib.file_digest(stream, 'sha256').hexdigest()} *database.dump\n"
        if (latest / "database.dump.sha256").read_text(encoding="ascii") != expected:
            raise ValueError("Checksum của dump staging không hợp lệ.")
        archive_snapshot(snapshot, temporary, destination, "atlas-quizz-staging")


def extract_snapshot(snapshot, destination):
    with tarfile.open(snapshot, "r:gz") as archive:
        members = archive.getmembers()
        names = sorted(item.name for item in members)
        allowed = SNAPSHOT_DATA + ("SHA256SUMS",)
        if names not in (sorted(allowed), sorted(allowed + (IMAGE_REF,))) or any(
            not item.isfile() for item in members
        ):
            raise ValueError("Bản sao lưu chứa danh sách tệp không hợp lệ.")
        archive.extractall(destination, members=members, filter="data")
    if (destination / "SHA256SUMS").read_text(encoding="ascii") != checksums(destination):
        raise ValueError("Checksum của bản sao lưu không khớp.")
    validate_app_key(destination / "app-key")


def restore_database(state, project, dump, runtime_dir):
    with dump.open("rb") as stream:
        subprocess.run(
            compose(state, project, runtime_dir)
            + [
                "exec", "-T", "--user", "postgres", "postgres",
                "pg_restore", "--username=postgres", f"--dbname={DATABASE}",
                "--no-owner", "--no-privileges", "--single-transaction", "--exit-on-error",
            ],
            stdin=stream,
            check=True,
        )


def install_release(source, destination):
    with tempfile.TemporaryDirectory(prefix=".release-", dir=destination.parent) as work:
        temporary = Path(work)
        with tarfile.open(source, "r:gz") as archive:
            members = archive.getmembers()
            if any(not member.isfile() and not member.isdir() for member in members):
                raise ValueError("Release chỉ được chứa tệp và thư mục.")
            archive.extractall(temporary, members=members, filter="data")

        binary = temporary / "atlas-quizz"
        if (
            not binary.is_file()
            or not os.access(binary, os.X_OK)
            or not (temporary / "public/build/manifest.json").is_file()
            or not (temporary / "resources/views").is_dir()
        ):
            raise ValueError("Release thiếu binary, giao diện hoặc Vite manifest.")

        for path in temporary.rglob("*"):
            path.chmod(0o755 if path.is_dir() or path == binary else 0o644)
        temporary.chmod(0o755)
        temporary.rename(destination)


def activate(state, candidate):
    if (
        candidate.parent != state or not candidate.name.startswith(".runtime-")
        or not (candidate / "compose.yml").is_file() or not (candidate / "runtime.env").is_file()
    ):
        raise ValueError("Cấu hình candidate không hợp lệ.")
    with tempfile.TemporaryDirectory(prefix=".activate-", dir=state) as temporary:
        pointer = Path(temporary) / "current"
        pointer.symlink_to(candidate.name, target_is_directory=True)
        os.replace(pointer, state / "current")


def main():
    os.umask(0o077)
    parser = argparse.ArgumentParser()
    commands = parser.add_subparsers(dest="action", required=True)
    create = commands.add_parser("create")
    create.add_argument("state", type=Path)
    create.add_argument("project")
    create.add_argument("backups", type=Path)
    create.add_argument("--pg-backup-script", type=Path, default=POSTGRES_DIR / "backup.sh")
    create.add_argument("--image")
    export = commands.add_parser("export-staging")
    export.add_argument("source", type=Path)
    export.add_argument("service_env", type=Path)
    export.add_argument("destination", type=Path)
    prepare = commands.add_parser("prepare-backups")
    prepare.add_argument("destination", type=Path)
    publish = commands.add_parser("publish")
    publish.add_argument("source", type=Path)
    publish.add_argument("destination", type=Path)
    extract = commands.add_parser("extract")
    extract.add_argument("source", type=Path)
    extract.add_argument("destination", type=Path)
    restore = commands.add_parser("restore")
    restore.add_argument("state", type=Path)
    restore.add_argument("project")
    restore.add_argument("dump", type=Path)
    restore.add_argument("--runtime-dir", type=Path, required=True)
    activate_command = commands.add_parser("activate")
    activate_command.add_argument("state", type=Path)
    activate_command.add_argument("candidate", type=Path)
    release = commands.add_parser("release")
    release.add_argument("source", type=Path)
    release.add_argument("destination", type=Path)
    arguments = parser.parse_args()

    match arguments.action:
        case "create":
            create_snapshot(arguments.state, arguments.project, arguments.backups, arguments.pg_backup_script, arguments.image)
        case "export-staging":
            export_staging(arguments.source, arguments.service_env, arguments.destination)
        case "prepare-backups":
            ensure_private_directory(arguments.destination)
        case "publish":
            publish_snapshot(arguments.source, arguments.destination)
        case "extract":
            extract_snapshot(arguments.source, arguments.destination)
        case "restore":
            restore_database(arguments.state, arguments.project, arguments.dump, arguments.runtime_dir)
        case "activate":
            activate(arguments.state, arguments.candidate)
        case "release":
            install_release(arguments.source, arguments.destination)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, tarfile.TarError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from None
