from __future__ import annotations

import copy
from typing import Any

from .check_export_bar import check_export_bar
from .check_tokenizer_hash import check_tokenizer_hash
from .constants import EMBED_ASSET_SUFFIX, ENCODE_ASSET_SUFFIX
from .manifest_error import ManifestError
from .validate_coverage import validate_coverage

# These ext keys were written by the retired one-asset CoreML build, so the pair's manifest drops them.
SINGLE_ASSET_EXT_KEYS = ("artifacts", "tools", "converter_script_sha256")


def _asset_digest(entries: list[dict[str, Any]], suffix: str) -> str:
    for entry in entries:
        if entry["path"].endswith(suffix):
            return entry["sha256"]
    raise ManifestError(f"packed entries have no {suffix} asset")


def two_asset_manifest(manifest: dict[str, Any], entries: list[dict[str, Any]],
                       record: dict[str, Any]) -> dict[str, Any]:
    """Return manifest as it records the two-asset pair entries and its export record.

    entries is pack_two_asset's (or plan_two_asset's) result; they replace
    the manifest's vocab.txt and aimodel_dir entries, after the files kept.
    ext.coreai_export becomes check_export_bar's block for record, checked
    against the sha256 of the entries whose paths end -embed.aimodel and
    -encode.aimodel. ext's SINGLE_ASSET_EXT_KEYS (artifacts, tools,
    converter_script_sha256) are dropped where present: they were written by the
    retired one-asset CoreML build. Every other ext key is kept.
    manifest is not changed: the result is a deep copy.
    Raises ManifestError when tokenizer_hash is not the entries' vocab.txt
    digest, an embed or encode entry is missing, or the result fails apple
    coverage; ExportBarError when record misses its bar or is not for these
    embed and encode digests.
    """
    vocab_hash = next((entry["sha256"] for entry in entries if entry["path"] == "vocab.txt"), None)
    check_tokenizer_hash(manifest.get("tokenizer_hash"), vocab_hash, "packed vocab.txt")
    digests = (_asset_digest(entries, EMBED_ASSET_SUFFIX), _asset_digest(entries, ENCODE_ASSET_SUFFIX))
    export = check_export_bar(record, digests)
    result = copy.deepcopy(manifest)
    kept = [
        entry
        for entry in result.get("files", [])
        if entry.get("path") != "vocab.txt" and entry.get("type") != "aimodel_dir"
    ]
    result["files"] = kept + copy.deepcopy(entries)
    ext = result.setdefault("ext", {})
    for key in SINGLE_ASSET_EXT_KEYS:
        ext.pop(key, None)
    # The whole block is replaced: a one-asset export's toolchain fields
    # describe a different program than the pair's, so none of them carry over.
    ext["coreai_export"] = export
    validate_coverage(result, "apple")
    return result
