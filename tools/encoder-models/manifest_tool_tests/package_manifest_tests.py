"""verify_package_files and the verify-package subcommand over a generic package manifest."""

from __future__ import annotations

import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from manifest_tools import ManifestError, _main, verify_package_files  # noqa: E402

_IDENTITY = {"kind": "token_scorer", "model_id": "fixture-scorer-v1", "model_version": "e" * 40}
_GRAPH_SHA = "eef93e1d14482804277fca0172464032d1a4fdbcc338524059fa1e861454ad4d"
_WEIGHTS_SHA = "9a129038d9a00aed0cf6a7ea059ca50a813449061ab87848cf1a13eafdf33b2c"


def _drop_weights(manifest: dict, root: Path) -> None:
    (root / "scorer.weights").unlink()


def _extra_dotfile(manifest: dict, root: Path) -> None:
    (root / ".DS_Store").write_bytes(b"finder")


_FAILURES = [
    ("digest mismatch", lambda m, r: m["files"][0].update(sha256="0" * 64)),
    ("missing entry", _drop_weights),
    ("extra dotfile entry", _extra_dotfile),
    ("wrong model_version", lambda m, r: m.update(model_version="f" * 40)),
]


class PackageManifestTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory(prefix="package-manifest-tests-")
        self.base = Path(self.temporary.name)

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def _package(self, name: str) -> tuple[Path, Path, dict]:
        root = self.base / name
        root.mkdir()
        (root / "scorer.onnx").write_bytes(b"graph")
        (root / "scorer.weights").write_bytes(b"weights")
        manifest = {**_IDENTITY, "files": [{"path": "scorer.onnx", "sha256": _GRAPH_SHA},
                                           {"path": "scorer.weights", "sha256": _WEIGHTS_SHA}]}
        return root, self.base / f"{name}.json", manifest

    def test_verify_package_files(self) -> None:
        with self.subTest(case="good"):
            root, path, manifest = self._package("good")
            path.write_text(json.dumps(manifest))
            self.assertEqual(verify_package_files(path, root, _IDENTITY), manifest)
        for index, (case, breach) in enumerate(_FAILURES):
            with self.subTest(case=case):
                root, path, manifest = self._package(f"bad-{index}")
                breach(manifest, root)
                path.write_text(json.dumps(manifest))
                with self.assertRaises(ManifestError):
                    verify_package_files(path, root, _IDENTITY)

    def test_verify_package_subcommand(self) -> None:
        root, path, manifest = self._package("cli")
        path.write_text(json.dumps(manifest))
        argv = ["verify-package", "--manifest", str(path), "--root", str(root), "--platform", "onnx",
                "--model-id", "fixture-scorer-v1"]
        rows = [
            ("match", "token_scorer", "e" * 40, 0, f"verified onnx package manifest: {path}\n"),
            ("wrong revision", "token_scorer", "f" * 40, 1, ""),
            ("wrong kind", "classifier", "e" * 40, 1, ""),
        ]
        for case, kind, revision, code, output in rows:
            with self.subTest(case=case):
                out = io.StringIO()
                with redirect_stdout(out), redirect_stderr(io.StringIO()):
                    rc = _main([*argv, "--kind", kind, "--revision", revision])
                self.assertEqual((rc, out.getvalue()), (code, output))


if __name__ == "__main__":
    unittest.main()
