"""Manifest coverage, identity and directory-digest checks."""

from __future__ import annotations

import hashlib
import json
import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from manifest_tools import (  # noqa: E402
    DIRECTORY_HASH_DOMAIN,
    ManifestError,
    artifact_digest,
    directory_sha256,
    sha256_file,
    validate_coverage,
    verify_manifest_files,
)
from manifest_tool_tests.manifest_record_support import cross_manifest_record, onnx_files  # noqa: E402


IDENTITY = {
    "model_id": "fixture-w60",
    "model_version": "a" * 40,
    "dim": 3,
    "pooling": "cls",
    "query_prefix": "query: ",
    "doc_prefix": "",
    "window_words": 60,
    "overlap_divisor": 2,
    "max_spans": 32,
    "max_sequence": 8,
}


class ManifestToolsTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory(prefix="encoder-manifest-tests-")
        self.root = Path(self.temporary.name)
        self.files = onnx_files(self.root)

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def manifest(self) -> dict[str, object]:
        return {
            **IDENTITY,
            "tokenizer_hash": sha256_file(self.root / "vocab.txt"),
            "files": [dict(entry) for entry in self.files],
            "ext": {
                "hf_repo": "Fixture/source-model",
                "hf_revision": "a" * 40,
            },
        }

    def write_manifest(self, value: dict[str, object]) -> Path:
        path = self.root / "manifest.json"
        path.write_text(json.dumps(value))
        return path

    def test_cross_encoder_manifest_verifies_with_its_own_identity(self) -> None:
        path = self.root / "cross.json"
        path.write_text(json.dumps(cross_manifest_record(self.root, self.files)))
        identity = {
            "kind": "cross_encoder",
            "model_id": "fixture-cross-v1",
            "model_version": "b" * 40,
            "max_sequence": 8,
            "pool": 5,
            "head": 3,
            "spans": 2,
            "rrf_k": 60,
        }
        verify_manifest_files(path, self.root, "onnx", expected_identity=identity)
        # An encoder identity never matches a cross-encoder record.
        with self.assertRaises(ManifestError):
            verify_manifest_files(path, self.root, "onnx", expected_identity=IDENTITY)

    def test_complete_onnx_manifest_verifies(self) -> None:
        manifest = self.write_manifest(self.manifest())
        verified = verify_manifest_files(manifest, self.root, "onnx", IDENTITY)
        self.assertEqual(verified["model_id"], "fixture-w60")

    def test_linux_platform_is_unsupported(self) -> None:
        manifest = self.write_manifest(self.manifest())
        with self.assertRaisesRegex(ManifestError, "unsupported platform 'linux'"):
            verify_manifest_files(manifest, self.root, "linux", IDENTITY)

    def test_missing_vocab_entry_is_rejected(self) -> None:
        value = self.manifest()
        value["files"] = [entry for entry in value["files"] if entry["path"] != "vocab.txt"]  # type: ignore[index]
        with self.assertRaisesRegex(ManifestError, "cover exactly vocab.txt"):
            verify_manifest_files(self.write_manifest(value), self.root, "onnx", IDENTITY)

    def test_wrong_digest_is_rejected(self) -> None:
        value = self.manifest()
        value["files"][0]["sha256"] = "0" * 64  # type: ignore[index]
        with self.assertRaisesRegex(ManifestError, "vocab.txt: sha256 mismatch"):
            verify_manifest_files(self.write_manifest(value), self.root, "onnx", IDENTITY)

    def test_wrong_identity_is_rejected(self) -> None:
        value = self.manifest()
        value["pooling"] = "mean"
        with self.assertRaisesRegex(ManifestError, "pooling mismatch"):
            verify_manifest_files(self.write_manifest(value), self.root, "onnx", IDENTITY)

    def test_non_hex_pending_digest_is_rejected(self) -> None:
        value = self.manifest()
        value["files"][0]["sha256"] = "PENDING"  # type: ignore[index]
        with self.assertRaisesRegex(ManifestError, "not 64 lowercase"):
            verify_manifest_files(self.write_manifest(value), self.root, "onnx", IDENTITY)

    def test_onnx_manifest_covers_vocab_and_one_graph_directory(self) -> None:
        """RUST_ONNX_ENCODER_SPEC Part 5: the onnx platform is vocab.txt plus one
        onnx_dir, digested as a directory like aimodel_dir."""
        graphs = self.root / "Fixture"
        graphs.mkdir()
        (graphs / "Fixture-r1_l32.onnx").write_bytes(b"graph-1x32")
        (graphs / "Fixture-r16_l128.onnx").write_bytes(b"graph-16x128")
        (graphs / "Fixture.weights").write_bytes(b"shared-weights")
        digest = directory_sha256(graphs)
        manifest = {
            "files": [
                {"path": "vocab.txt", "sha256": "0" * 64},
                {"path": "Fixture", "sha256": digest, "type": "onnx_dir"},
            ]
        }
        entries = validate_coverage(manifest, "onnx")
        self.assertEqual([entry["path"] for entry in entries], ["vocab.txt", "Fixture"])
        self.assertEqual(artifact_digest(graphs, "onnx_dir"), digest)
        with self.assertRaises(ManifestError):
            validate_coverage({"files": [{"path": "vocab.txt", "sha256": "0" * 64}]}, "onnx")
        with self.assertRaises(ManifestError):
            validate_coverage(
                {"files": [{"path": "vocab.txt", "sha256": "0" * 64},
                           {"path": "Fixture.onnx", "sha256": digest, "type": "onnx_dir"}]},
                "onnx",
            )
        with self.assertRaises(ManifestError):
            validate_coverage(
                {"files": [{"path": "vocab.txt", "sha256": "0" * 64},
                           {"path": "Fixture", "sha256": digest, "type": "aimodel_dir"}]},
                "onnx",
            )

    def test_directory_hash_uses_framed_relative_paths_and_bytes(self) -> None:
        artifact = self.root / "Fixture.aimodel"
        nested = artifact / "sub"
        nested.mkdir(parents=True)
        (artifact / "same").write_bytes(b"one")
        (nested / "same").write_bytes(b"two")

        expected = hashlib.sha256(DIRECTORY_HASH_DOMAIN)
        for relative, content in (("same", b"one"), ("sub/same", b"two")):
            encoded = relative.encode("utf-8")
            expected.update(struct.pack(">Q", len(encoded)))
            expected.update(encoded)
            expected.update(struct.pack(">Q", len(content)))
            expected.update(content)
        self.assertEqual(directory_sha256(artifact), expected.hexdigest())
