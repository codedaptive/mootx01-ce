from __future__ import annotations

from collections.abc import Callable
from pathlib import Path

from .manifest_error import ManifestError
from .planned_asset import PlannedAsset
from .release_gh import ReleaseGh
from .sha256_file import sha256_file


def _verify_file(item: PlannedAsset, path: Path) -> None:
    try:
        if not path.is_file():
            raise ManifestError(f"{path}: missing file")
        if path.stat().st_size != item.size_bytes:
            raise ManifestError(f"{path}: size mismatch")
        if sha256_file(path) != item.sha256:
            raise ManifestError(f"{path}: sha256 mismatch")
    except OSError as error:
        raise ManifestError(f"{path}: {error}") from error


def _keep(item: PlannedAsset, assets: list[dict]) -> bool:
    for asset in assets:
        if asset["name"] != item.asset:
            continue
        label = f"{item.tag} {item.asset}: release asset"
        size = asset.get("size")
        if size != item.size_bytes:
            raise ManifestError(f"{label} size {size} differs from {item.size_bytes}")
        digest = asset.get("digest")
        if digest is None:
            raise ManifestError(f"{label} has no digest")
        if digest != "sha256:" + item.sha256:
            raise ManifestError(f"{label} digest {digest} differs from sha256:{item.sha256}")
        return True
    return False


def publish_release_assets(
    plan: list[PlannedAsset], folder: Path, gh: ReleaseGh, dry_run: bool, emit: Callable[[str], None]
) -> None:
    """Check the entire plan before publishing, then emit each completed action in order.

    A failed upload leaves earlier lines visible but emits no line of its own.
    A dry run emits the prefixed plan without creating releases or uploading assets.
    """
    for item in plan:
        _verify_file(item, folder / item.asset)
    tags = dict.fromkeys(item.tag for item in plan)
    releases = {tag: gh.release_assets(tag) for tag in tags}
    keep = {item for item in plan if _keep(item, releases[item.tag] or [])}

    prefix = "dry-run: " if dry_run else ""
    for item in plan:
        if releases[item.tag] is None:
            if not dry_run:
                gh.create_release(item.tag)
            releases[item.tag] = []
            emit(f"{prefix}create {item.tag}")
        if item in keep:
            emit(f"{prefix}keep {item.tag} {item.asset}")
            continue
        if not dry_run:
            gh.upload_asset(item.tag, folder / item.asset)
        emit(f"{prefix}upload {item.tag} {item.asset}")
