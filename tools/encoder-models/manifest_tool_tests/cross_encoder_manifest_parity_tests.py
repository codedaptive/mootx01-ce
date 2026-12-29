"""The cross-encoder and ONNX manifests against the packaged profile and each other."""

from __future__ import annotations

import json
import re
import sys
import unittest
from pathlib import Path

# Isolated Python omits the script folder, so anchor the local module import here.
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from manifest_tools import validate_coverage  # noqa: E402


class CrossEncoderManifestParityTests(unittest.TestCase):
    """Assert that `cross-encoder-models-apple.json` and
    `cross-encoder-models-onnx.json` are consistent with the packaged profile
    (`CrossEncoderProfile.minilmL6`) declared in code and with each other.
    """

    _REPO_ROOT = Path(__file__).parent.parent.parent.parent
    _PROFILE_SOURCE = (
        _REPO_ROOT / "packages" / "kits" / "CorpusKit"
        / "Sources" / "CorpusKit" / "Encoder" / "CrossEncoderProfile.swift"
    )
    _APPLE_MANIFEST = (
        _REPO_ROOT / "tools" / "encoder-models" / "cross-encoder-models-apple.json"
    )
    _ONNX_MANIFEST = (
        _REPO_ROOT / "tools" / "encoder-models" / "cross-encoder-models-onnx.json"
    )
    _ONNX_ENCODER_MANIFEST = (
        _REPO_ROOT / "tools" / "encoder-models" / "encoder-models-onnx.json"
    )

    def _load_manifest(self, path: Path) -> dict:
        return json.loads(path.read_text())

    def test_onnx_manifests_cover_vocab_and_one_graph_directory_with_the_six_shapes(self) -> None:
        """The Rust build's manifests (RUST_ONNX_ENCODER_SPEC Part 5): the same
        identity as the apple ones, vocab.txt plus one onnx_dir, and the six
        product shapes recorded by the export."""
        for path, apple in ((self._ONNX_MANIFEST, self._APPLE_MANIFEST),
                            (self._ONNX_ENCODER_MANIFEST,
                             self._REPO_ROOT / "tools" / "encoder-models" / "encoder-models-arctic-v2-apple.json")):
            data = self._load_manifest(path)
            apple_data = self._load_manifest(apple)
            for key in ("model_id", "model_version", "tokenizer_hash", "max_sequence"):
                self.assertEqual(data.get(key), apple_data.get(key), f"{path.name}: {key}")
            entries = validate_coverage(data, "onnx")
            self.assertEqual(len(entries), 2, path.name)
            export = data["ext"]["onnx_export"]
            self.assertEqual(export["dtype"], "float16", path.name)
            self.assertEqual(
                sorted(export["shapes"]),
                sorted(["r1_l32", "r1_l64", "r16_l128", "r64_l128", "r16_l256", "r1_l512"]),
                path.name,
            )
            self.assertEqual(sorted(export["shapes"]), sorted(apple_data["ext"]["coreai_export"]["shapes"]),
                             f"{path.name}: the ONNX and Core AI exports carry the same shapes")

    def test_apple_manifest_exists_and_has_cross_encoder_kind(self) -> None:
        data = self._load_manifest(self._APPLE_MANIFEST)
        self.assertEqual(
            data.get("kind"),
            "cross_encoder",
            f"{self._APPLE_MANIFEST.name}: expected kind='cross_encoder', got {data.get('kind')!r}",
        )

    def _code_profile_model_version(self) -> str:
        """Read the 40-char model version from the Swift CrossEncoderProfile source.

        Parses `modelVersion: "..."` from CrossEncoderProfile.swift so the test
        reads from one authoritative source instead of duplicating the constant.
        """
        match = re.search(r'modelVersion:\s*"([0-9a-f]{40})"', self._PROFILE_SOURCE.read_text())
        self.assertIsNotNone(match, f"Cannot find modelVersion in {self._PROFILE_SOURCE}")
        return match.group(1)  # type: ignore[union-attr]

    def _code_profile_model_id(self) -> str:
        """Read the model id from the Swift CrossEncoderProfile source.

        Parses `modelID: "..."`; the file declares one, in `minilmL6`.
        """
        match = re.search(r'modelID:\s*"([^"]+)"', self._PROFILE_SOURCE.read_text())
        self.assertIsNotNone(match, f"Cannot find modelID in {self._PROFILE_SOURCE}")
        return match.group(1)  # type: ignore[union-attr]

    def test_apple_manifest_model_version_matches_code_profile(self) -> None:
        """model_version in the Apple manifest must equal the full 40-char hash
        in `CrossEncoderProfile.minilmL6.modelVersion`."""
        data = self._load_manifest(self._APPLE_MANIFEST)
        self.assertEqual(
            data.get("model_version"),
            self._code_profile_model_version(),
            f"{self._APPLE_MANIFEST.name}: model_version mismatch with code profile",
        )

    def test_apple_manifest_model_id_matches_code_profile(self) -> None:
        data = self._load_manifest(self._APPLE_MANIFEST)
        self.assertEqual(
            data.get("model_id"),
            self._code_profile_model_id(),
            f"{self._APPLE_MANIFEST.name}: model_id mismatch with code profile",
        )
