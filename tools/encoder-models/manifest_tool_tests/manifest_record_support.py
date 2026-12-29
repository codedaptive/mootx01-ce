"""Manifest record setup: the build-all profile printer, the cross-encoder record and files, the pack-onnx tree and a classifier package."""

from __future__ import annotations

from pathlib import Path

_PRINT_PROFILE = (
    'unset APPLE_MANIFEST ONNX_MANIFEST; PROFILE="$1"; SCRIPT_DIR="$2"; '
    'source "$SCRIPT_DIR/build-all.d/profile.sh"; '
    "printf '%s\\n%s\\n' \"$MODEL_ID\" \"$APPLE_MANIFEST\""
)


def cross_manifest_record(root: Path, files: list[dict]) -> dict:
    from manifest_tools import sha256_file

    return {"kind": "cross_encoder", "model_id": "fixture-cross-v1", "model_version": "b" * 40,
            "max_sequence": 8, "pool": 5, "head": 3, "spans": 2, "rrf_k": 60,
            "tokenizer_hash": sha256_file(root / "vocab.txt"), "files": files,
            "ext": {"hf_repo": "owner/cross", "hf_revision": "b" * 40}}


def onnx_files(root: Path) -> list[dict]:
    from manifest_tools import directory_sha256, sha256_file

    graphs = root / "CrossFixture"
    graphs.mkdir()
    (graphs / "r1_l32.onnx").write_bytes(b"graph")
    (graphs / "weights.bin").write_bytes(b"cross weights")
    (root / "vocab.txt").write_bytes(b"[PAD]\n[UNK]\n[CLS]\n[SEP]\n")
    return [{"path": "vocab.txt", "sha256": sha256_file(root / "vocab.txt")},
            {"path": graphs.name, "sha256": directory_sha256(graphs), "type": "onnx_dir"}]


def onnx_pack_tree(root: Path) -> Path:
    artifact = root / "Art"
    (artifact / "sub").mkdir(parents=True)
    (root / "vocab.txt").write_bytes(b"[PAD]\n[UNK]\n")
    (artifact / "Art-r1_l256.onnx").write_bytes(b"graph")
    (artifact / "Art.weights").write_bytes(b"weights")
    (artifact / "a-b").write_bytes(b"sorts after the capitals")
    (artifact / "sub" / "z.bin").write_bytes(b"nested")
    return artifact


def classifier_package(root: Path, platform: str) -> dict:
    from manifest_tools import directory_sha256, sha256_file

    if platform == "apple":
        asset = root / "model.aimodel"
        (asset / "weights").mkdir(parents=True)
        (asset / "model.mil").write_bytes(b"program")
        (asset / "weights" / "weight.bin").write_bytes(b"classifier weights")
        receipt = root / "model.aimodel.export-receipt.json"
        receipt.write_text('{"passed": true}')
        files = [{"path": asset.name, "sha256": directory_sha256(asset), "type": "aimodel_dir"},
                 {"path": receipt.name, "sha256": sha256_file(receipt)}]
    else:
        graph = root / "model.onnx"
        weights = root / "FGZ-fixture.weights"
        receipt = root / "model.onnx.export-receipt.json"
        graph.write_bytes(b"graph")
        weights.write_bytes(b"weights")
        receipt.write_text('{"passed": true}')
        files = [{"path": path.name, "sha256": sha256_file(path)} for path in (graph, weights, receipt)]
    tokenizer = root / "tokenizer.json"
    tokenizer.write_text('{"model": {"type": "Unigram"}}')
    files.append({"path": tokenizer.name, "sha256": sha256_file(tokenizer)})
    return {"kind": "classifier", "model_id": "fixture-classifier-v1",
            "model_version": "c" * 40, "files": files}
