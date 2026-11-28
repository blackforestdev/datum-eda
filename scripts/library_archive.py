#!/usr/bin/env python3
"""Archive a closed Datum SQLite library in Git-sized parts, or restore its exact bytes."""
import argparse
from contextlib import closing, contextmanager, nullcontext
import gzip
import hashlib
import json
import mmap
import os
from pathlib import Path
import re
import sqlite3
import tempfile

import library_archive_delta as delta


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


def read_manifest(directory):
    manifest = json.loads((directory / "manifest.json").read_text())
    version = manifest["format"]
    if type(version) is not int or version not in (1, 2):
        raise ValueError("unsupported library archive format")
    size = manifest["bytes"]
    if type(size) is not int or size <= 0 or not re.fullmatch("[0-9a-f]{64}", manifest["sha256"]):
        raise ValueError("invalid database length or digest")
    if manifest["role"] not in ("installed", "workspace"):
        raise ValueError("unsupported library role")
    count = (size + PART_BYTES - 1) // PART_BYTES
    if not isinstance(manifest["parts"], list) or len(manifest["parts"]) != count:
        raise ValueError("invalid library part count")
    if version == 2:
        delta.check_size(size)
        if manifest["page_bytes"] != delta.PAGE_BYTES or type(manifest["page_bytes"]) is not int:
            raise ValueError("unsupported delta page size")
    return manifest


def restore_parts(directory, manifest, output, base=None):
    digest = hashlib.sha256()
    for index, part in enumerate(manifest["parts"]):
        name = f"library-{index:04d}.part"
        size = min(PART_BYTES, manifest["bytes"] - index * PART_BYTES)
        if base is None:
            if part != name:
                raise ValueError("invalid library part sequence")
            with gzip.open(directory / name, "rb") as stream:
                data = stream.read(size + 1)
        else:
            if not isinstance(part, dict) or part.get("file") != name:
                raise ValueError("invalid delta part sequence")
            data = delta.decode(directory / name, part, size, base)
        if len(data) != size:
            raise ValueError("restored part differs from its declared length")
        output.write(data)
        digest.update(data)
    if digest.hexdigest() != manifest["sha256"]:
        raise ValueError("restored library differs from its manifest")


@contextmanager
def mapped_base(directory, pin, temp_parent):
    name = pin["archive"]
    if not isinstance(name, str) or not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_-]*", name):
        raise ValueError("invalid base archive name")
    base_dir = directory.parent / name
    manifest = read_manifest(base_dir)
    if manifest["format"] != 1 or manifest["role"] != "workspace":
        raise ValueError("a development delta requires a standalone workspace base")
    delta.check_size(pin["bytes"])
    if (pin["bytes"], pin["sha256"]) != (manifest["bytes"], manifest["sha256"]):
        raise ValueError("base archive differs from its pinned identity")
    with tempfile.TemporaryFile(dir=temp_parent) as base:
        restore_parts(base_dir, manifest, base)
        base.flush()
        with mmap.mmap(base.fileno(), 0, access=mmap.ACCESS_READ) as mapped:
            yield mapped


def archive(source, directory, base_directory=None):
    # Pin a coherent main-file snapshot while a DELETE-journal reader is active.
    with closing(sqlite3.connect(source.resolve().as_uri() + "?mode=ro", uri=True)) as db:
        db.execute("BEGIN")
        role = inspect(db)
        if db.execute("PRAGMA journal_mode").fetchone() != ("delete",):
            raise ValueError("archive a closed standalone database in DELETE journal mode")
        directory.parent.mkdir(parents=True, exist_ok=True)
        if directory.exists() or directory.is_symlink():
            raise FileExistsError(directory)
        manifest = dict(format=1, role=role, parts=[])
        if base_directory is not None:
            if role != "workspace" or base_directory.resolve().parent != directory.resolve().parent:
                raise ValueError("use a workspace and its sibling standalone base archive")
            old = read_manifest(base_directory)
            pin = dict(archive=base_directory.name, bytes=old["bytes"], sha256=old["sha256"])
            manifest.update(format=2, base=pin, page_bytes=delta.PAGE_BYTES)
        with tempfile.TemporaryDirectory(dir=directory.parent) as temp:
            staged = Path(temp) / "archive"
            staged.mkdir()
            context = mapped_base(directory, manifest["base"], temp) if base_directory else nullcontext()
            with context as base, source.open("rb") as stream:
                index = delta.page_index(base) if base is not None else None
                digest = hashlib.sha256()
                size = 0
                while block := stream.read(PART_BYTES):
                    digest.update(block)
                    size += len(block)
                    name = f"library-{len(manifest['parts']):04d}.part"
                    if base is None:
                        encoded = gzip.compress(block, compresslevel=3, mtime=0)
                        manifest["parts"].append(name)
                    else:
                        encoded = delta.encode(block, base, index)
                        manifest["parts"].append(dict(file=name, bytes=len(encoded),
                                                      sha256=hashlib.sha256(encoded).hexdigest()))
                    (staged / name).write_bytes(encoded)
            manifest.update(bytes=size, sha256=digest.hexdigest())
            (staged / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
            staged.rename(directory)


def restore(directory, destination, expected_role=None):
    if destination.exists() or destination.is_symlink():
        raise FileExistsError(f"library already exists: {destination}")
    manifest = read_manifest(directory)
    if expected_role and manifest["role"] != expected_role:
        raise ValueError("unexpected library role")
    destination.parent.mkdir(parents=True, exist_ok=True)
    context = nullcontext()
    if manifest["format"] == 2:
        if manifest["role"] != "workspace":
            raise ValueError("a development delta requires a workspace")
        context = mapped_base(directory, manifest["base"], destination.parent)
    with tempfile.NamedTemporaryFile(dir=destination.parent) as staged:
        with context as base:
            restore_parts(directory, manifest, staged, base)
        staged.flush()
        os.fsync(staged.fileno())
        with closing(sqlite3.connect(Path(staged.name).as_uri() + "?mode=ro", uri=True)) as db:
            role = inspect(db)
            if role != manifest["role"]:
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
    pack.add_argument("--base", type=Path, help="sibling standalone workspace archive for a development delta")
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
        archive(args.database, args.archive, args.base)
    elif args.action == "restore":
        restore(args.archive, args.database)
    else:
        destination = args.data_root / "datum-eda/library/library.sqlite"
        if args.action == "install-development":
            restore(LIBRARY / "development/designer-workspace", destination, "workspace")
        else:
            restore(LIBRARY / "release", destination, "installed")


if __name__ == "__main__":
    main()
