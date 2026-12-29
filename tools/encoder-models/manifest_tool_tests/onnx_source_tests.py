"""The pinned ONNX source checks: verify_onnx_source and onnx_export_plan."""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from manifest_tools import ManifestError, onnx_export_plan, verify_onnx_source  # noqa: E402
from manifest_tool_tests.onnx_source_support import (  # noqa: E402
    GRAPH_SHA,
    ONNX_FILES,
    WEIGHTS_SHA,
    onnx_plan_manifest,
    onnx_source_manifest,
)


class OnnxSourceTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory(prefix="onnx-source-tests-")
        self.root = Path(self.temporary.name)

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def test_verify_onnx_source(self) -> None:
        source = self.root / "source"
        source.mkdir()
        (source / "g.onnx").write_bytes(b"graph bytes")
        (source / "w.weights").write_bytes(b"weight bytes")
        rows = [
            ("good", onnx_source_manifest({"path": "g.onnx", "sha256": GRAPH_SHA}), None),
            ("wrong digest", onnx_source_manifest({"path": "g.onnx", "sha256": "0" * 64}),
             f"g.onnx: sha256 mismatch; expected {'0' * 64}, got {GRAPH_SHA}"),
            ("missing ext", {"files": []}, "ext.onnx_source must record"),
            ("unsafe path", onnx_source_manifest({"path": "../g.onnx", "sha256": GRAPH_SHA}), "must be a bare file name"),
            ("missing file", onnx_source_manifest({"path": "g.onnx", "sha256": GRAPH_SHA},
                                     {"path": "absent.weights", "sha256": WEIGHTS_SHA}), "absent.weights: onnx source file is missing"),
        ]
        for label, manifest, error in rows:
            with self.subTest(label):
                if error is None:
                    self.assertEqual(verify_onnx_source(manifest, source), (source / "g.onnx", source / "w.weights"))
                    continue
                with self.assertRaises(ManifestError) as raised:
                    verify_onnx_source(manifest, source)
                self.assertIn(error, str(raised.exception))

    def test_onnx_export_plan(self) -> None:
        export = {"shapes": ["r1_l256"], "weights_file": "Art.weights"}
        rows = [
            ("good", onnx_plan_manifest(export), ("Art", "r1_l256", "Art.weights", 3)),
            ("missing onnx_export", onnx_plan_manifest(None), "manifest ext.onnx_export must record shapes and weights_file"),
            ("two shapes", onnx_plan_manifest({**export, "shapes": ["r1_l128", "r1_l256"]}),
             "ext.onnx_export.shapes must hold exactly one shape, got ['r1_l128', 'r1_l256']"),
            ("weights path", onnx_plan_manifest({**export, "weights_file": "sub/Art.weights"}),
             "ext.onnx_export.weights_file must be a bare file name, got 'sub/Art.weights'"),
            ("zero external tensors", onnx_plan_manifest(export, 0),
             "ext.onnx_source.external_tensors must be a positive count, got 0"),
            ("missing ext", {"files": ONNX_FILES}, "manifest ext must record onnx_export and onnx_source"),
            ("missing onnx_source", {"files": ONNX_FILES, "ext": {"onnx_export": export}},
             "manifest ext.onnx_source must record external_tensors"),
            ("non-dict onnx_source", {"files": ONNX_FILES, "ext": {"onnx_export": export, "onnx_source": 3}},
             "manifest ext.onnx_source must record external_tensors"),
        ]
        for label, manifest, expected in rows:
            with self.subTest(label):
                if isinstance(expected, tuple):
                    self.assertEqual(onnx_export_plan(manifest), expected)
                    continue
                with self.assertRaises(ManifestError) as raised:
                    onnx_export_plan(manifest)
                self.assertEqual(str(raised.exception), expected)
