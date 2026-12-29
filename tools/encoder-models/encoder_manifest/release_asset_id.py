from __future__ import annotations

from .manifest_error import ManifestError


def release_asset_id(release: object, name: str) -> int:
    """Return the id of the asset named exactly `name` in a GitHub release object.

    `release` is the decoded body of the REST API's releases/tags/<tag> answer.
    fetch-release.sh asks for this id to download a private release asset, which
    GitHub serves only through releases/assets/<id>. The match is exact, so an
    asset whose name merely starts with `name` is not taken. The id must be an
    int and not a bool: bool is an int subclass, and True is no asset id.
    """
    assets = release.get("assets") if isinstance(release, dict) else None
    if not isinstance(assets, list):
        raise ManifestError(f"release lists no assets; cannot find asset {name}")
    for asset in assets:
        if isinstance(asset, dict) and asset.get("name") == name:
            asset_id = asset.get("id")
            if not isinstance(asset_id, int) or isinstance(asset_id, bool):
                raise ManifestError(f"release asset {name} has no integer id")
            return asset_id
    raise ManifestError(f"release has no asset named {name}")
