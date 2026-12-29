from __future__ import annotations

from typing import Iterable

from .constants import EMBED_ASSET_SUFFIX
from .two_asset_names import two_asset_names


def two_asset_artifact(model_paths: Iterable[str]) -> str | None:
    """Return the artifact name A when model_paths is exactly two_asset_names(A).

    Returns None for anything else: a lone half, halves of two different
    artifacts, a third path beside the pair, or the empty name ("-embed.aimodel").
    """
    paths = set(model_paths)
    embed = [path for path in paths if path.endswith(EMBED_ASSET_SUFFIX)]
    if len(paths) != 2 or len(embed) != 1:
        return None
    artifact = embed[0][: -len(EMBED_ASSET_SUFFIX)]
    if not artifact or paths != set(two_asset_names(artifact)):
        return None
    return artifact
