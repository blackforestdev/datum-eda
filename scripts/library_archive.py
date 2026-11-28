#!/usr/bin/env python3
"""Archive a closed Datum SQLite library in Git-sized parts, or restore its exact bytes."""
import argparse
from contextlib import closing
import gzip
import hashlib
import json
import os
from pathlib import Path
import sqlite3
import tempfile


PART_BYTES = 32 * 1024 * 1024
LIBRARY = Path(__file__).resolve().parents[1] / "library"


def inspect(connection):
    if connection.execute("PRAGMA application_id").fetchone() != (0x44544C42,):
        raise ValueError("expected a Datum library")
    role, version = connection.execute(
        "SELECT role, schema_version FROM store_metadata WHERE singleton = 1"
    ).fetchone()
    if version != 2 or connection.execute("PRAGMA user_version").fetchone() != (2,):
        raise ValueError("expected a DBV2 library")
    return role


def archive(source, directory):
    # Pin a DELETE-journal snapshot while reading the main file. A WAL database
    # can have committed pages outside the file and cannot be archived this way.
    with closing(sqlite3.connect(source.resolve().as_uri() + "?mode=ro", uri=True)) as db:
        db.execute("BEGIN")
        role = inspect(db)
        if db.execute("PRAGMA journal_mode").fetchone() != ("delete",):
            raise ValueError("archive a closed standalone database in DELETE journal mode")
        directory.parent.mkdir(parents=True, exist_ok=True)
        if directory.exists():
            raise FileExistsError(directory)
        with tempfile.TemporaryDirectory(dir=directory.parent) as temp:
            staged = Path(temp) / "archive"
            staged.mkdir()
            parts = []
            digest = hashlib.sha256()
            size = 0
            with source.open("rb") as stream:
                while block := stream.read(PART_BYTES):
                    digest.update(block)
                    size += len(block)
                    name = f"library-{len(parts):04d}.part"
                    (staged / name).write_bytes(gzip.compress(block, compresslevel=3, mtime=0))
                    parts.append(name)
            manifest = dict(format=1, role=role, bytes=size, sha256=digest.hexdigest(), parts=parts)
            (staged / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
            staged.rename(directory)


def restore(directory, destination, expected_role=None):
    if destination.exists() or destination.is_symlink():
        raise FileExistsError(f"library already exists: {destination}")
    manifest = json.loads((directory / "manifest.json").read_text())
    if manifest["format"] != 1 or not manifest["parts"]:
        raise ValueError("unsupported or empty library archive")
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=destination.parent) as staged:
        digest = hashlib.sha256()
        for index, name in enumerate(manifest["parts"]):
            if name != f"library-{index:04d}.part":
                raise ValueError("invalid library part sequence")
            with gzip.open(directory / name, "rb") as part:
                while block := part.read(1024 * 1024):
                    staged.write(block)
                    digest.update(block)
        if staged.tell() != manifest["bytes"] or digest.hexdigest() != manifest["sha256"]:
            raise ValueError("restored library differs from its manifest")
        staged.flush()
        os.fsync(staged.fileno())
        with closing(sqlite3.connect(Path(staged.name).as_uri() + "?mode=ro", uri=True)) as db:
            role = inspect(db)
            if role != manifest["role"] or (expected_role and role != expected_role):
                raise ValueError(f"unexpected library role: {role}")
        if expected_role == "installed":
            os.fchmod(staged.fileno(), 0o644)
        os.link(staged.name, destination)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    pack = commands.add_parser("pack")
    pack.add_argument("database", type=Path)
    pack.add_argument("archive", type=Path)
    unpack = commands.add_parser("restore")
    unpack.add_argument("archive", type=Path)
    unpack.add_argument("database", type=Path)
    install = commands.add_parser("install", help="install the tracked, published release into a data root")
    install.add_argument("data_root", type=Path, help="for example /usr/local/share")
    development = commands.add_parser(
        "install-development", help="install the selected development workspace into a fresh data root"
    )
    development.add_argument("data_root", type=Path, help="the development user's XDG data home")
    args = parser.parse_args()
    if args.action == "pack":
        archive(args.database, args.archive)
    elif args.action == "restore":
        restore(args.archive, args.database)
    else:
        destination = args.data_root / "datum-eda/library/library.sqlite"
        if args.action == "install-development":
            restore(LIBRARY / "development/sealed-footprints", destination, "workspace")
        else:
            restore(LIBRARY / "release", destination, "installed")


if __name__ == "__main__":
    main()
