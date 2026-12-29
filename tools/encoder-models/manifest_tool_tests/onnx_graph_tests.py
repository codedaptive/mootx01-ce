"""The imported ONNX graph pieces: verify_imported_graph and rewrite_external_locations."""

from __future__ import annotations

import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from manifest_tools import ManifestError, rewrite_external_locations, verify_imported_graph  # noqa: E402
from manifest_tool_tests.onnx_source_support import GRAPH_SHA, onnx_tensor, pinned_graph_manifest  # noqa: E402


class OnnxGraphTests(unittest.TestCase):
    def test_verify_imported_graph(self) -> None:
        absent = "ext.onnx_export.graph_sha256['Art-r1_l256.onnx'] is absent or not 64 lowercase hex characters"
        rows = [
            ("matching digest", pinned_graph_manifest({"Art-r1_l256.onnx": GRAPH_SHA}), None),
            ("wrong digest", pinned_graph_manifest({"Art-r1_l256.onnx": "0" * 64}),
             f"Art-r1_l256.onnx: sha256 mismatch; expected {'0' * 64}, got {GRAPH_SHA}"),
            ("missing entry", pinned_graph_manifest({"Art-r1_l128.onnx": GRAPH_SHA}), absent),
            ("non-hex value", pinned_graph_manifest({"Art-r1_l256.onnx": GRAPH_SHA.upper()}), absent),
        ]
        for label, manifest, error in rows:
            with self.subTest(label):
                if error is None:
                    self.assertEqual(verify_imported_graph(manifest, "Art-r1_l256.onnx", b"graph bytes"), GRAPH_SHA)
                    continue
                with self.assertRaises(ManifestError) as raised:
                    verify_imported_graph(manifest, "Art-r1_l256.onnx", b"graph bytes")
                self.assertEqual(str(raised.exception), error)

    def test_rewrite_external_locations(self) -> None:
        inline = onnx_tensor("inline", 0)
        tensors = [inline, onnx_tensor("a", 1, location="lab.weights", offset="0"),
                   onnx_tensor("b", 1, location="lab.weights", offset="64"), onnx_tensor("c", 1, location="old.weights")]
        counts = rewrite_external_locations(SimpleNamespace(initializer=tensors), "MiniLM-L6-v2.weights")
        self.assertEqual(counts, {"lab.weights": 2, "old.weights": 1})
        self.assertEqual([{e.key: e.value for e in t.external_data} for t in tensors[1:]], [
            {"location": "MiniLM-L6-v2.weights", "offset": "0"},
            {"location": "MiniLM-L6-v2.weights", "offset": "64"},
            {"location": "MiniLM-L6-v2.weights"},
        ])
        self.assertEqual(inline.external_data, [])
        with self.assertRaisesRegex(ManifestError, "external tensor 'd' has no location entry"):
            rewrite_external_locations(SimpleNamespace(initializer=[onnx_tensor("d", 1, offset="0")]), "x.weights")
