from __future__ import annotations

from pathlib import Path
from typing import Any

from .constants import EMBED_ASSET_SUFFIX, ENCODE_ASSET_SUFFIX, SHA256_RE
from .manifest_error import ManifestError
from .two_asset_artifact import two_asset_artifact


def _file_entries(manifest: dict[str, Any]) -> list[dict[str, Any]]:
    entries = manifest.get("files")
    if not isinstance(entries, list) or not entries:
        raise ManifestError("manifest files must be a non-empty array")
    seen: set[str] = set()
    checked: list[dict[str, Any]] = []
    for entry in entries:
        if not isinstance(entry, dict):
            raise ManifestError("every manifest file entry must be an object")
        path = entry.get("path")
        expected = entry.get("sha256")
        if not isinstance(path, str) or not path or Path(path).is_absolute() or ".." in Path(path).parts:
            raise ManifestError(f"unsafe manifest path {path!r}")
        if path in seen:
            raise ManifestError(f"duplicate manifest path {path!r}")
        seen.add(path)
        if not isinstance(expected, str) or not SHA256_RE.fullmatch(expected):
            raise ManifestError(f"{path}: sha256 is absent or not 64 lowercase hex characters")
        checked.append(entry)
    return checked


def validate_coverage(manifest: dict[str, Any], platform: str) -> list[dict[str, Any]]:
    """Return manifest's file entries when they cover exactly platform's files.

    Raises ManifestError for a malformed entry, a missing or extra file, or an
    unsupported platform.
    """
    entries = _file_entries(manifest)
    paths = {entry["path"] for entry in entries}
    if platform == "apple":
        # An apple manifest covers exactly vocab.txt and its Core AI model
        # assets, in one of two forms. The single form (ADR-029) is one
        # aimodel_dir, the asset the macOS 27 / iOS 27 seams batch through.
        # The two-asset form is the embed and encode folders two_asset_names
        # gives for one artifact name.
        model_paths = {entry["path"] for entry in entries if entry.get("type") == "aimodel_dir"}
        if len(model_paths) == 1:
            (path,) = model_paths
            # A lone "-embed" or "-encode" asset is half of a pair, not a single model.
            accepted = path.endswith(".aimodel") and not path.endswith((EMBED_ASSET_SUFFIX, ENCODE_ASSET_SUFFIX))
        else:
            accepted = two_asset_artifact(model_paths) is not None
        if not accepted or paths != {"vocab.txt", *model_paths}:
            raise ManifestError(
                "apple manifest must cover exactly vocab.txt and either one aimodel_dir "
                "named <A>.aimodel or the two aimodel_dirs <A>-embed.aimodel and <A>-encode.aimodel"
            )
    elif platform == "onnx":
        # RUST_ONNX_ENCODER_SPEC Part 5: an onnx manifest covers exactly
        # vocab.txt and one onnx_dir, the fixed-shape fp16 graphs the Rust
        # seams run through ONNX Runtime on every platform.
        model_entries = [entry for entry in entries if entry.get("type") == "onnx_dir"]
        if len(model_entries) != 1 or paths != {"vocab.txt", model_entries[0]["path"]}:
            raise ManifestError("onnx manifest must cover exactly vocab.txt and one onnx_dir")
        if "/" in model_entries[0]["path"] or model_entries[0]["path"].endswith((".aimodel", ".onnx")):
            raise ManifestError("onnx artifact must be the graph directory, named for the artifact")
    else:
        raise ManifestError(f"unsupported platform {platform!r}")
    return entries
