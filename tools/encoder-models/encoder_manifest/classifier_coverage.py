from __future__ import annotations

from typing import Any

from .constants import (
    CLASSIFIER_COREAI_ASSET,
    CLASSIFIER_ONNX_GRAPH,
    CLASSIFIER_RECEIPT_SUFFIX,
    CLASSIFIER_TOKENIZER,
)
from .manifest_error import ManifestError
from .validate_coverage import _file_entries


def classifier_coverage(manifest: dict[str, Any], platform: str) -> list[dict[str, Any]]:
    entries = _file_entries(manifest)
    types = {entry["path"]: entry.get("type") for entry in entries}
    tokenizer = CLASSIFIER_TOKENIZER
    if platform == "apple":
        asset = CLASSIFIER_COREAI_ASSET
        expected = {asset: "aimodel_dir", asset + CLASSIFIER_RECEIPT_SUFFIX: None, tokenizer: None}
        rule = f"exactly the aimodel_dir {asset}, {asset}{CLASSIFIER_RECEIPT_SUFFIX} and {tokenizer} beside it"
    elif platform == "onnx":
        graph = CLASSIFIER_ONNX_GRAPH
        weights = [path for path in types if path.endswith(".weights") and "/" not in path]
        receipt = graph + CLASSIFIER_RECEIPT_SUFFIX
        rule = f"exactly {graph}, one <name>.weights and {tokenizer}, optionally {receipt}, none typed"
        if len(weights) != 1:
            raise ManifestError(f"onnx classifier manifest must cover {rule}; got {sorted(types)}")
        expected = {graph: None, weights[0]: None, tokenizer: None}
        if receipt in types:
            expected[receipt] = None
    else:
        raise ManifestError(f"unsupported platform {platform!r}")
    if types != expected:
        raise ManifestError(f"{platform} classifier manifest must cover {rule}; got {sorted(types)}")
    return entries
