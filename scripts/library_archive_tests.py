"""Regression checks for the versioned library archive CLI and page delta."""
import hashlib
import json
from pathlib import Path
import sqlite3
import struct
import tempfile
import unittest
import zlib

import library_archive as archive
import library_archive_delta as delta


class LibraryArchiveTest(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.base = b"A" * delta.PAGE_BYTES + b"B" * delta.PAGE_BYTES

    def decode(self, data, size):
        path = self.root / "part"
        path.write_bytes(data)
        part = dict(bytes=len(data), sha256=hashlib.sha256(data).hexdigest())
        return delta.decode(path, part, size, self.base)

    def test_moved_repeated_and_literal_pages(self):
        data = self.base[::-1] + self.base + b"C" * delta.PAGE_BYTES
        encoded = delta.encode(data, self.base, delta.page_index(self.base))
        self.assertEqual(self.decode(encoded, len(data)), data)

    def test_reject_damaged_frames(self):
        literal = struct.pack("<II", 4, delta.LITERAL)
        shared = struct.pack("<II", 4, 0)
        frames = [struct.pack("<II", 8, 0), struct.pack("<II", 4, 2), literal,
                  shared + b"x", literal + bytes(delta.PAGE_BYTES + 1)]
        for frame in frames:
            with self.subTest(frame=frame[:10]), self.assertRaises(ValueError):
                self.decode(zlib.compress(frame), delta.PAGE_BYTES)
        for data in [zlib.compress(shared)[:-1], zlib.compress(shared) + b"extra"]:
            with self.assertRaises(ValueError):
                self.decode(data, delta.PAGE_BYTES)

    def test_workspace_round_trip_and_refusals(self):
        db = self.root / "library.sqlite"
        with sqlite3.connect(db) as conn:
            conn.executescript("""
                PRAGMA application_id=0x44544c42;
                PRAGMA user_version=2;
                CREATE TABLE store_metadata(singleton,role,schema_version);
                INSERT INTO store_metadata VALUES(1,'workspace',2);
            """)
        conn.close()
        base = self.root / "base"
        integrated = self.root / "integrated"
        archive.archive(db, base)
        with sqlite3.connect(db) as conn:
            conn.execute("CREATE TABLE added(id)")
        conn.close()
        archive.archive(db, integrated, base)
        restored = self.root / "restored"
        archive.restore(integrated, restored, "workspace")
        self.assertEqual(restored.read_bytes(), db.read_bytes())
        with self.assertRaises(FileExistsError):
            archive.restore(integrated, restored)
        with self.assertRaises(FileExistsError):
            archive.archive(db, base)
        other = self.root / "other"
        with self.assertRaises(ValueError):
            archive.restore(integrated, other, "installed")
        path = integrated / "manifest.json"
        for key, value in [("format", True), ("page_bytes", 512), ("sha256", "0" * 64),
                           ("base.archive", "../base"), ("base.sha256", "0" * 64),
                           ("parts.0.sha256", "0" * 64)]:
            manifest = json.loads(path.read_bytes())
            original = path.read_bytes()
            target = manifest
            keys = key.split(".")
            for field in keys[:-1]:
                target = target[int(field) if isinstance(target, list) else field]
            target[keys[-1]] = value
            path.write_text(json.dumps(manifest))
            with self.subTest(key=key), self.assertRaises(ValueError):
                archive.restore(integrated, other)
            self.assertFalse(other.exists())
            path.write_bytes(original)


if __name__ == "__main__":
    unittest.main()
