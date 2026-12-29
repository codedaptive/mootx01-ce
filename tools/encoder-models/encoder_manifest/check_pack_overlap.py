from __future__ import annotations

import os
from pathlib import Path
from typing import Iterable

from .manifest_error import ManifestError

_Identity = tuple[int, int]


def _identity(path: Path) -> _Identity | None:
    try:
        stat = os.stat(path)
    except (FileNotFoundError, NotADirectoryError):
        return None
    except PermissionError as error:
        raise ManifestError(f"cannot read {path}: {error}") from error
    return stat.st_dev, stat.st_ino


def _lineage(real: Path) -> set[_Identity]:
    # Identities of the resolved path and every existing ancestor: a path lies
    # inside whatever directory any of these is.
    return {identity for identity in map(_identity, (real, *real.parents)) if identity is not None}


def _spelled_overlap(real_source: Path, real_target: Path) -> bool:
    # Path.resolve() keeps the typed letter case, so this catches exact
    # spellings only; it still catches a source that does not exist (a missing
    # vocab), which has no identity of its own to compare.
    return real_source == real_target or real_source in real_target.parents or real_target in real_source.parents


def check_pack_overlap(sources: Iterable[Path], targets: Iterable[Path]) -> None:
    """Refuse a pack whose targets overlap its sources.

    A target overlaps a source when it is the source, lies inside it, or
    holds it: the pack would delete or overwrite its own input. For every
    path that exists, the file identity (device and inode, symlinks
    followed) of the path and of each existing ancestor is compared, which
    catches symlink, hard-link and case-variant aliases. The resolved paths
    are also compared (equal, ancestor or descendant), which covers targets
    not yet created. Raises ManifestError naming both paths, and refuses
    with ManifestError ("cannot read ...") a source, target or ancestor it
    is not permitted to stat, since its identity cannot be compared.
    """
    resolved_targets = [(target, target.resolve()) for target in targets]
    for source in sources:
        real_source = source.resolve()
        source_identity, source_lineage = _identity(real_source), _lineage(real_source)
        for target, real_target in resolved_targets:
            target_identity = _identity(real_target)
            if (
                _spelled_overlap(real_source, real_target)
                or (source_identity is not None and source_identity in _lineage(real_target))
                or (target_identity is not None and target_identity in source_lineage)
            ):
                raise ManifestError(f"pack target {target} overlaps source {source}")
