"""ONNX source import setup: the pinned digests, the source and plan manifests, the stand-in onnx module and the import-onnx-source.py runner."""

from __future__ import annotations

import importlib.util
import io
import json
import sys
from contextlib import contextmanager, redirect_stderr, redirect_stdout
from pathlib import Path
from types import ModuleType, SimpleNamespace
from unittest.mock import patch

GRAPH_SHA = "26d0900dac51fc6d16dfda2b932b2eeb10c2b3c1517d6e6365e224d05c23fcc3"
WEIGHTS_SHA = "6b9c304209dca572b06cc6d356ce64fc98b8137eb6ac3f6f9e5bedd2bf6e7f70"
VOCAB_SHA = "baaffec70d0b8f0f47664f0efc76a998ef632783831b56cc18f0e6c5cf316087"
ONNX_FILES = [{"path": "vocab.txt", "sha256": "a" * 64}, {"path": "Art", "sha256": "b" * 64, "type": "onnx_dir"}]
IMPORT_SCRIPT = Path(__file__).resolve().parent.parent / "import-onnx-source.py"


def onnx_source_manifest(graph: dict, weights: dict | None = None) -> dict:
    """A manifest whose ext.onnx_source pins graph and weights; weights default to w.weights at WEIGHTS_SHA."""
    weights = weights or {"path": "w.weights", "sha256": WEIGHTS_SHA}
    return {"ext": {"onnx_source": {"graph": graph, "weights": weights}}}


def onnx_plan_manifest(export: object, external: object = 3) -> dict:
    """A manifest covering ONNX_FILES with the given ext.onnx_export and external tensor count."""
    return {"files": ONNX_FILES, "ext": {"onnx_export": export, "onnx_source": {"external_tensors": external}}}


def pinned_graph_manifest(graph_sha256: object) -> dict:
    """A manifest holding only ext.onnx_export.graph_sha256."""
    return {"ext": {"onnx_export": {"graph_sha256": graph_sha256}}}


def onnx_tensor(name: str, data_location: int, **entries: str) -> SimpleNamespace:
    """An initializer stand-in with onnx's attribute shape."""
    return SimpleNamespace(name=name, data_location=data_location,
                           external_data=[SimpleNamespace(key=k, value=v) for k, v in entries.items()])


@contextmanager
def fake_onnx():
    """Stand in for onnx: load returns a model with one external initializer at w.weights.

    The model serializes its initializers as they are when SerializeToString is called, as JSON
    [[name, data_location, [[key, value], ...]], ...], so a rewrite of the external-data entries
    shows in the written graph bytes.
    """
    onnx = ModuleType("onnx")

    def load(path, load_external_data=True):
        graph = SimpleNamespace(initializer=[onnx_tensor("weight", 1, location="w.weights", offset="0")])
        return SimpleNamespace(graph=graph, SerializeToString=lambda: json.dumps(
            [[t.name, t.data_location, [[e.key, e.value] for e in t.external_data]] for t in graph.initializer]
        ).encode())

    onnx.load = load
    with patch.dict(sys.modules, {"onnx": onnx}):
        yield


def onnx_import_inputs(root: Path, graph_sha256: str) -> list[str]:
    """Write the source files, vocab, empty output dir and manifest import-onnx-source.py reads; return its arguments."""
    source = root / "source"
    source.mkdir()
    (source / "g.onnx").write_bytes(b"graph bytes")
    (source / "w.weights").write_bytes(b"weight bytes")
    (root / "out").mkdir()
    vocab = root / "vocab.txt"
    vocab.write_bytes(b"[PAD]\n[UNK]\n")
    manifest = root / "manifest.json"
    manifest.write_text(json.dumps({"files": ONNX_FILES, "tokenizer_hash": VOCAB_SHA, "ext": {
        "onnx_source": {"graph": {"path": "g.onnx", "sha256": GRAPH_SHA},
                        "weights": {"path": "w.weights", "sha256": WEIGHTS_SHA}, "external_tensors": 1},
        "onnx_export": {"shapes": ["r1_l256"], "weights_file": "Art.weights",
                        "graph_sha256": {"Art-r1_l256.onnx": graph_sha256}},
    }}))
    return ["--manifest", str(manifest), "--source-dir", str(source), "--vocab", str(vocab),
            "--output-dir", str(root / "out")]


def run_import_onnx_source(argv: list[str]) -> tuple[int, str, str]:
    """Load import-onnx-source.py by path under fake_onnx and run its main with argv; return (rc, stdout, stderr)."""
    spec = importlib.util.spec_from_file_location("import_onnx_source", IMPORT_SCRIPT)
    module = importlib.util.module_from_spec(spec)
    out, err = io.StringIO(), io.StringIO()
    with fake_onnx(), patch.object(sys, "argv", [str(IMPORT_SCRIPT), *argv]), redirect_stdout(out), redirect_stderr(err):
        spec.loader.exec_module(module)
        rc = module.main()
    return rc, out.getvalue(), err.getvalue()
