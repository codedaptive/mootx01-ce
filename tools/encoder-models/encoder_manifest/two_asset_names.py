from __future__ import annotations

from .constants import EMBED_ASSET_SUFFIX, ENCODE_ASSET_SUFFIX
from .manifest_error import ManifestError


def two_asset_names(artifact_name: str) -> tuple[str, str]:
    """Return the (embed, encode) asset folder names for artifact_name.

    Raises ManifestError when artifact_name is empty: a bare "-embed.aimodel"
    names no artifact.
    """
    if not artifact_name:
        raise ManifestError("two-asset artifact name must not be empty")
    return artifact_name + EMBED_ASSET_SUFFIX, artifact_name + ENCODE_ASSET_SUFFIX
