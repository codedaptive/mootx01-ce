"""The classifier manifest kind: coverage, identity and digests of a classifier package."""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from manifest_tools import (  # noqa: E402
    ManifestError,
    _main,
    classifier_coverage,
    classifier_identity,
    verify_classifier_files,
)
from manifest_tool_tests.manifest_record_support import classifier_package  # noqa: E402

_TOOLS = Path(__file__).resolve().parent.parent
_IDENTITY = {"kind": "classifier", "model_id": "fixture-classifier-v1", "model_version": "c" * 40}


def _drop(manifest: dict, suffix: str) -> None:
    manifest["files"] = [entry for entry in manifest["files"] if not entry["path"].endswith(suffix)]


def _receipt_inside(manifest: dict, root: Path) -> None:
    (root / "model.aimodel.export-receipt.json").rename(root / "model.aimodel" / "export-receipt.json")
    manifest["files"][1]["path"] = "model.aimodel/export-receipt.json"


def _rename(manifest: dict, root: Path, old: str, new: str) -> None:
    (root / old).rename(root / new)
    (root / f"{old}.export-receipt.json").rename(root / f"{new}.export-receipt.json")
    for entry in manifest["files"]:
        entry["path"] = entry["path"].replace(old, new)


def _extra_vocab(manifest: dict, root: Path) -> None:
    (root / "vocab.txt").write_text("[PAD]\n")
    manifest["files"].append({"path": "vocab.txt", "sha256": "a" * 64})


def _no_receipt(manifest: dict, root: Path) -> None:
    (root / "model.onnx.export-receipt.json").unlink()
    _drop(manifest, ".export-receipt.json")


_ACCEPTED = [
    ("good package", "apple", lambda m, r: None),
    ("onnx with receipt", "onnx", lambda m, r: None),
    ("onnx without receipt", "onnx", _no_receipt),
]

_FAILURES = [
    ("receipt absent on disk", "apple", lambda m, r: (r / "model.aimodel.export-receipt.json").unlink(), None),
    ("receipt absent on disk", "onnx", lambda m, r: (r / "model.onnx.export-receipt.json").unlink(), None),
    ("manifest omits receipt", "apple", lambda m, r: _drop(m, ".export-receipt.json"), None),
    ("receipt inside model.aimodel", "apple", _receipt_inside, None),
    ("tokenizer absent on disk", "apple", lambda m, r: (r / "tokenizer.json").unlink(), None),
    ("tokenizer absent on disk", "onnx", lambda m, r: (r / "tokenizer.json").unlink(), None),
    ("manifest omits tokenizer", "apple", lambda m, r: _drop(m, "tokenizer.json"), None),
    ("manifest omits tokenizer", "onnx", lambda m, r: _drop(m, "tokenizer.json"), None),
    ("tokenizer digest mismatch", "onnx", lambda m, r: m["files"][3].update(sha256="0" * 64), None),
    ("extra vocab.txt entry", "apple", _extra_vocab, None),
    ("extra vocab.txt entry", "onnx", _extra_vocab, None),
    ("weights entry missing", "onnx", lambda m, r: _drop(m, ".weights"), None),
    ("digest mismatch", "onnx", lambda m, r: m["files"][0].update(sha256="0" * 64), None),
    ("digest mismatch", "apple", lambda m, r: m["files"][0].update(sha256="0" * 64), None),
    ("wrong model_version", "apple", lambda m, r: m.update(model_version="d" * 40), None),
    ("kind not classifier", "onnx", lambda m, r: m.update(kind="cross_encoder"), None),
    ("graph not named model.onnx", "onnx", lambda m, r: _rename(m, r, "model.onnx", "C-r1_l1024.onnx"), None),
    ("asset not named model.aimodel", "apple", lambda m, r: _rename(m, r, "model.aimodel", "C.aimodel"), None),
    ("unsupported platform", "apple", lambda m, r: None, "linux"),
]


class ClassifierManifestTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory(prefix="classifier-manifest-tests-")
        self.root = Path(self.temporary.name)

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def _package(self, name: str, platform: str) -> tuple[Path, Path, dict]:
        root = self.root / name
        root.mkdir()
        return root, root / "manifest.json", classifier_package(root, platform)

    def test_verify_classifier_files(self) -> None:
        for index, (case, platform, change) in enumerate(_ACCEPTED):
            with self.subTest(case=case, platform=platform):
                root, path, manifest = self._package(f"good-{index}", platform)
                change(manifest, root)
                path.write_text(json.dumps(manifest))
                self.assertEqual(verify_classifier_files(path, root, platform, _IDENTITY), manifest)
        for index, (case, platform, breach, run_platform) in enumerate(_FAILURES):
            with self.subTest(case=case, platform=platform):
                root, path, manifest = self._package(f"bad-{index}", platform)
                breach(manifest, root)
                path.write_text(json.dumps(manifest))
                with self.assertRaises(ManifestError):
                    verify_classifier_files(path, root, run_platform or platform, _IDENTITY)

    def test_classifier_coverage(self) -> None:
        manifest = json.loads((_TOOLS / "classifier-models-apple.json").read_text())
        paths = [entry["path"] for entry in classifier_coverage(manifest, "apple")]
        self.assertEqual(sorted(paths), ["model.aimodel", "model.aimodel.export-receipt.json", "tokenizer.json"])

    def test_classifier_identity(self) -> None:
        args = type("Args", (), {"model_id": "m", "revision": "r"})()
        self.assertEqual(classifier_identity(args), {"kind": "classifier", "model_id": "m", "model_version": "r"})

    def test_verify_classifier_subcommand(self) -> None:
        root, path, manifest = self._package("cli", "onnx")
        path.write_text(json.dumps(manifest))
        argv = ["verify-classifier", "--manifest", str(path), "--root", str(root), "--platform", "onnx",
                "--model-id", "fixture-classifier-v1"]
        for case, revision, expected in (("match", "c" * 40, 0), ("wrong revision", "d" * 40, 1)):
            with self.subTest(case=case):
                self.assertEqual(_main([*argv, "--revision", revision]), expected)


if __name__ == "__main__":
    unittest.main()
