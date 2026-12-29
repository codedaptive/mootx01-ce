"""The release tarballs: pack_onnx_tarball and pack_file_tarball."""

from __future__ import annotations

import gzip
import os
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from manifest_tools import ManifestError, pack_file_tarball, pack_onnx_tarball  # noqa: E402
from manifest_tool_tests.manifest_record_support import onnx_pack_tree  # noqa: E402


class OnnxTarballTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory(prefix="onnx-tarball-tests-")
        self.root = Path(self.temporary.name)

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def test_pack_onnx_tarball(self) -> None:
        artifact = onnx_pack_tree(self.root / "tree")
        first = self.root / "first.tar.gz"
        pack_onnx_tarball(self.root / "tree", "Art", first)
        raw = first.read_bytes()
        self.assertEqual((raw[3], raw[4:8], raw[8]), (0, b"\0\0\0\0", 2))
        data = gzip.decompress(raw)
        self.assertEqual((data[257:265], data[1024:1028]), (b"ustar\x0000", b"Art/"))
        with tarfile.open(first) as tar:
            members = [(m.name, m.type, m.mode, m.uid, m.gid, m.uname, m.gname, m.mtime) for m in tar.getmembers()]
            vocab = tar.extractfile("vocab.txt").read()
        file_row, dir_row = (tarfile.REGTYPE, 0o644, 0, 0, "", "", 946684800), (tarfile.DIRTYPE, 0o755, 0, 0, "", "", 946684800)
        self.assertEqual(members, [
            ("vocab.txt", *file_row), ("Art", *dir_row), ("Art/Art-r1_l256.onnx", *file_row),
            ("Art/Art.weights", *file_row), ("Art/a-b", *file_row), ("Art/sub", *dir_row), ("Art/sub/z.bin", *file_row),
        ])
        self.assertEqual(vocab, b"[PAD]\n[UNK]\n")
        os.utime(artifact / "Art.weights", (1_000_000, 1_000_000))
        (artifact / "a-b").chmod(0o600)
        second = self.root / "second.tar.gz"
        pack_onnx_tarball(self.root / "tree", "Art", second)
        self.assertEqual(second.read_bytes(), raw)

    def test_pack_onnx_tarball_refusals(self) -> None:
        rows = [
            ("extra root entry", lambda root: (root / "extra.txt").write_bytes(b"x"), "must hold exactly vocab.txt and Art"),
            ("symlink", lambda root: (root / "Art" / "link").symlink_to(root / "vocab.txt"), "symlink is not allowed"),
            ("existing tarball", lambda root: (root.parent / "out.tar.gz").write_bytes(b"old"), "tarball already exists"),
        ]
        for label, plant, error in rows:
            with self.subTest(label), tempfile.TemporaryDirectory(prefix="pack-onnx-refusal-") as name:
                root = Path(name) / "tree"
                onnx_pack_tree(root)
                plant(root)
                tarball = Path(name) / "out.tar.gz"
                before = tarball.read_bytes() if tarball.exists() else None
                with self.assertRaisesRegex(ManifestError, error):
                    pack_onnx_tarball(root, "Art", tarball)
                self.assertEqual(tarball.read_bytes() if tarball.exists() else None, before)

    def _sources(self) -> list[Path]:
        (self.root / "one").mkdir()
        (self.root / "two").mkdir()
        files = [(self.root / "one" / "c.txt", b"ccc"), (self.root / "two" / "a.bin", b"a"), (self.root / "one" / "B.json", b"{}\n")]
        for path, data in files:
            path.write_bytes(data)
        return [path for path, _ in files]

    def test_pack_file_tarball(self) -> None:
        sources = self._sources()
        file_row, dir_row = (tarfile.REGTYPE, 0o644, 0, 0, "", 946684800), (tarfile.DIRTYPE, 0o755, 0, 0, "", 946684800)
        rows = [
            ("flat", None, [("B.json", *file_row, 3), ("a.bin", *file_row, 1), ("c.txt", *file_row, 3)]),
            ("top folder", "pkg", [
                ("pkg", *dir_row, 0), ("pkg/B.json", *file_row, 3), ("pkg/a.bin", *file_row, 1), ("pkg/c.txt", *file_row, 3),
            ]),
        ]
        for label, top, expected in rows:
            with self.subTest(label):
                first = self.root / f"{label}-first.tar.gz"
                pack_file_tarball(sources, first, top)
                raw = first.read_bytes()
                self.assertEqual((raw[3], raw[4:8]), (0, b"\0\0\0\0"))
                with tarfile.open(first) as tar:
                    members = [(m.name, m.type, m.mode, m.uid, m.gid, m.uname, m.mtime, m.size) for m in tar.getmembers()]
                    contents = [tar.extractfile(m).read() for m in tar.getmembers() if m.isfile()]
                self.assertEqual(members, expected)
                self.assertEqual(contents, [b"{}\n", b"a", b"ccc"])
                os.utime(sources[0], (1_000_000, 1_000_000))
                sources[1].chmod(0o600)
                second = self.root / f"{label}-second.tar.gz"
                pack_file_tarball(sources, second, top)
                self.assertEqual(second.read_bytes(), raw)

    def test_pack_file_tarball_refusals(self) -> None:
        sources = self._sources()
        (self.root / "two" / "c.txt").write_bytes(b"other")
        (self.root / "link.txt").symlink_to(sources[0])
        old, dangling = self.root / "old.tar.gz", self.root / "dangling.tar.gz"
        old.write_bytes(b"old")
        dangling.symlink_to(self.root / "nowhere.tar.gz")
        out = self.root / "out.tar.gz"
        rows = [
            ("existing tarball", sources, old, None, "tarball already exists"),
            ("symlink tarball", sources, dangling, None, "tarball already exists"),
            ("no sources", [], out, None, "no files to pack"),
            ("symlink source", [self.root / "link.txt"], out, None, "must be a regular file"),
            ("directory source", [self.root / "one"], out, None, "must be a regular file"),
            ("duplicate name", [sources[0], self.root / "two" / "c.txt"], out, None, "share a member name"),
            ("empty top", sources, out, "", "top folder must be one plain name"),
            ("dot top", sources, out, ".", "top folder must be one plain name"),
            ("dot-dot top", sources, out, "..", "top folder must be one plain name"),
            ("slash top", sources, out, "a/b", "top folder must be one plain name"),
            ("backslash top", sources, out, "a\\b", "top folder must be one plain name"),
        ]
        for label, files, tarball, top, error in rows:
            with self.subTest(label):
                with self.assertRaisesRegex(ManifestError, error):
                    pack_file_tarball(files, tarball, top)
                self.assertFalse(out.exists() or out.is_symlink())
                self.assertEqual(old.read_bytes(), b"old")
                self.assertEqual((dangling.is_symlink(), (self.root / "nowhere.tar.gz").exists()), (True, False))
