"""check_private_paths and the check-private-paths subcommand over release tarballs and directories."""

from __future__ import annotations

import io
import sys
import tarfile
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from encoder_manifest.check_private_paths import CHUNK_BYTES  # noqa: E402
from manifest_tools import _main, check_private_paths  # noqa: E402


def _tarball(path: Path, members: dict[str, bytes]) -> Path:
    with tarfile.open(path, "w:gz") as archive:
        for name, data in members.items():
            info = tarfile.TarInfo(name)
            info.size = len(data)
            archive.addfile(info, io.BytesIO(data))
    return path


_TARBALLS = [
    ("clean tarball", {"pkg/model.json": b'{"kind": "classifier"}', "pkg/vocab.txt": b"[PAD]\n"}, []),
    ("/Users/alice in a small JSON member", {"pkg/metadata.json": b'{"description": "/Users/alice/hf/model"}'},
     ["pkg/metadata.json: /Users/alice"]),
    ("match split across the chunk boundary",
     {"pkg/big.weights": b"x" * (CHUNK_BYTES - 6) + b"/Users/carol/w" + b"y" * 64},
     ["pkg/big.weights: /Users/carol"]),
    ("name cut at the chunk end",
     {"pkg/big.weights": b"x" * (CHUNK_BYTES - 9) + b"/Users/ca" + b"rol/w"},
     ["pkg/big.weights: /Users/carol"]),
    ("/home/bob/", {"pkg/receipt.json": b'"/home/bob/runs"'}, ["pkg/receipt.json: /home/bob/"]),
    ("C:\\Users\\x", {"pkg/receipt.json": b"C:\\Users\\x\\data"}, ["pkg/receipt.json: C:\\Users\\x"]),
    ("D:/Users/eve", {"pkg/receipt.json": b"D:/Users/eve/data"}, ["pkg/receipt.json: /Users/eve", "pkg/receipt.json: D:/Users/eve"]),
    ("ai-model-lab", {"pkg/receipt.json": b"from ai-model-lab-runs"}, ["pkg/receipt.json: ai-model-lab"]),
    ("llm_models", {"pkg/receipt.json": b"under llm_models/hf"}, ["pkg/receipt.json: llm_models"]),
    ("one finding per member and pattern",
     {"a.json": b"/Users/amy/llm_models /Users/ben ai-model-lab", "b.json": b"/Users/cat"},
     ["a.json: /Users/amy", "a.json: ai-model-lab", "a.json: llm_models", "b.json: /Users/cat"]),
    ("Claude alone", {"pkg/metadata.json": b'{"author": "Claude"}'}, []),
    ("/Users alone", {"pkg/notes.txt": b"under /Users and /Users/ only"}, []),
]


class PrivatePathsTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory(prefix="private-paths-tests-")
        self.root = Path(self.temporary.name)

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def test_check_private_paths(self) -> None:
        for index, (case, members, expected) in enumerate(_TARBALLS):
            with self.subTest(case=case):
                tarball = _tarball(self.root / f"t{index}.tar.gz", members)
                self.assertEqual(check_private_paths(tarball), expected)
        with self.subTest(case="directory input"):
            directory = self.root / "package"
            (directory / "sub").mkdir(parents=True)
            (directory / "sub" / "notes.txt").write_bytes(b"cache in /home/bob/x")
            (directory / ".hidden").write_bytes(b"llm_models")
            (directory / "clean.json").write_bytes(b"{}")
            self.assertEqual(check_private_paths(directory), [".hidden: llm_models", "sub/notes.txt: /home/bob/"])

    def test_check_private_paths_subcommand(self) -> None:
        clean = _tarball(self.root / "clean.tar.gz", {"pkg/a.json": b"{}"})
        dirty = _tarball(self.root / "dirty.tar.gz", {"pkg/a.json": b"/Users/dan/x"})
        rows = [
            ("clean", [clean], 0, f"clean: {clean}\n"),
            ("finding", [dirty], 1, f"{dirty}: pkg/a.json: /Users/dan\n"),
            ("both", [clean, dirty], 1, f"{dirty}: pkg/a.json: /Users/dan\nclean: {clean}\n"),
        ]
        for case, paths, code, output in rows:
            with self.subTest(case=case):
                out = io.StringIO()
                with redirect_stdout(out):
                    rc = _main(["check-private-paths", *map(str, paths)])
                self.assertEqual((rc, out.getvalue()), (code, output))


if __name__ == "__main__":
    unittest.main()
