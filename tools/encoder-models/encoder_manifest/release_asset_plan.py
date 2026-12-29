from __future__ import annotations

from .manifest_error import ManifestError
from .planned_asset import PlannedAsset

ASSET_SIZE_CAP = 2147483648


def _planned_asset(row: dict, repo: str) -> PlannedAsset:
    identifier = row.get("id")
    if not isinstance(identifier, str) or not identifier.endswith(("-coreai", "-onnx")):
        raise ManifestError(f"{identifier}: expected a -coreai or -onnx suffix")
    tag = "models-" + identifier.rsplit("-", 1)[0]
    asset = row.get("archive")
    if not isinstance(asset, str) or not asset or "/" in asset:
        raise ManifestError(f"{identifier}: invalid archive name {asset!r}")
    expected = f"https://github.com/{repo}/releases/download/{tag}/{asset}"
    actual = row.get("expected_url")
    if actual != expected:
        raise ManifestError(f"{identifier}: expected {expected}, got {actual}")
    return _checked_asset(row, identifier, tag, asset)


def _checked_asset(row: dict, identifier: str, tag: str, asset: str) -> PlannedAsset:
    sha = row.get("sha256")
    if not isinstance(sha, str) or len(sha) != 64 or set(sha) - set("0123456789abcdef"):
        raise ManifestError(f"{identifier}: invalid sha256")
    size = row.get("size_bytes")
    if type(size) is not int or size <= 0:
        raise ManifestError(f"{identifier}: invalid size_bytes")
    if size > ASSET_SIZE_CAP:
        raise ManifestError(f"{asset}: size exceeds {ASSET_SIZE_CAP} bytes")
    return PlannedAsset(tag, asset, sha, size)


def release_asset_plan(rows: list, repo: str) -> list[PlannedAsset]:
    assets = {}
    for row in rows:
        item = _planned_asset(row, repo)
        if assets.setdefault(item.asset, item) != item:
            raise ManifestError(f"{item.asset}: conflicting release tag, sha256 or size_bytes")
    return list(assets.values())
