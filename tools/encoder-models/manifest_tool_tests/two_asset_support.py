"""Two-asset export setup: the stand-in Core AI, its signatures, the export tree, a passing export record and a tree snapshot."""

from __future__ import annotations

import json
import sys
from contextlib import contextmanager
from pathlib import Path
from types import ModuleType, SimpleNamespace
from unittest.mock import patch

import manifest_tools


@contextmanager
def fake_coreai():
    """Stand in for Core AI: functions are JSON signatures, or no file means no summary."""
    coreai = ModuleType("coreai")
    authoring = ModuleType("coreai.authoring")

    class AIModelAsset:
        def __init__(self, path):
            self.path = Path(path)

        @classmethod
        def load(cls, path):
            return cls(path)

        def summary(self, include_statistics=False):
            path = self.path / "functions"
            if not path.exists():
                return None
            functions = json.loads(path.read_text())
            return SimpleNamespace(
                function_names=list(functions),
                function_inputs=lambda name: [tuple(item) for item in functions[name][0]],
                function_outputs=lambda name: [tuple(item) for item in functions[name][1]],
            )

    authoring.AIModelAsset = AIModelAsset
    coreai.authoring = authoring
    with patch.dict(sys.modules, {"coreai": coreai, "coreai.authoring": authoring}):
        yield


def fixture_functions(half: str) -> dict:
    """Build the six expected Core AI signatures for one half."""
    functions = {}
    for shape in manifest_tools.SHAPE_LADDER:
        rows, length = (int(part[1:]) for part in shape.split("_"))
        tensor = f"NDArray (Float16, {rows} × {length})"
        embeddings = f"NDArray (Float16, {rows} × 384 × 1 × {length})"
        if half == "embed":
            inputs = [(name, tensor) for name in ("input_hi", "input_lo", "token_type_ids")]
            outputs = [("embeddings", embeddings)]
        else:
            inputs = [("embeddings", embeddings), ("attention_mask", tensor)]
            outputs = [("logits", f"NDArray (Float16, {rows})")]
        functions[f"{half}_{shape}"] = (inputs, outputs)
    return functions


def two_asset_fixture(root: Path, flat: bool = False) -> tuple[Path, Path, Path, Path, Path]:
    """Build a two-part export with JSON function signatures and vocabulary."""
    prefix = root / "flat" / "A" if flat else root / "export"
    embed = Path(f"{prefix}-embed.aimodel") if flat else root / "export-embed" / "model.aimodel"
    encode = Path(f"{prefix}-encode.aimodel") if flat else root / "export-encode" / "model.aimodel"
    for model, half in ((embed, "embed"), (encode, "encode")):
        (model / "nested").mkdir(parents=True)
        (model / "model.bin").write_bytes(f"{half} weights".encode())
        (model / "nested" / "metadata").write_bytes(b"metadata")
        (model / "functions").write_text(json.dumps(fixture_functions(half)))
        (model.parent / "inputs-embed_r1_l32.npz").write_bytes(b"not an asset")
    if flat:
        (prefix.parent / "A.export.json").write_text("{}")
        (prefix.parent / "A.samples").mkdir()
    vocab = root / "source-vocab.txt"
    vocab.write_bytes(b"[PAD]\n[UNK]\n")
    return prefix, embed, encode, vocab, root / "output"


def passing_export_record() -> dict:
    """A hand-written cross-encoder export record that meets the bar; a fixture, not a measurement."""
    shapes = list(manifest_tools.SHAPE_LADDER)
    return {
        "kind": "cross-encoder", "dtype": "float16", "output": {"logits": ["rows", "float16"]},
        "entrypoints": shapes,
        "checks": [{"entrypoint": shape, "max_abs_diff": 0.006, "all_rows_finite": True,
                    "top1": 0, "top1_float32": 0, "passed": True} for shape in shapes],
        "max_abs_diff": 0.006, "passed": True,
        "coreai_torch": "0.4.3", "coreai_core": "1.0.0b3", "torch": "2.9.0",
        "artifact": {"embed": "A-embed.aimodel", "encode": "A-encode.aimodel"},
        "asset_size_bytes": {"embed": 1, "encode": 1},
    }


def write_passing_export_record(root: Path, embed: Path, encode: Path) -> Path:
    """Write the fixture with digests of its source assets."""
    from manifest_tools import directory_sha256

    path = root / "export.json"
    record = passing_export_record()
    record["asset_sha256"] = {"embed": directory_sha256(embed), "encode": directory_sha256(encode)}
    path.write_text(json.dumps(record))
    return path


def tree_snapshot(root: Path) -> dict | None:
    """Capture directories and file contents, including an absent root."""
    if not root.exists():
        return None
    return {str(p.relative_to(root)): None if p.is_dir() else p.read_bytes()
            for p in root.rglob("*")}
