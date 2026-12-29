from __future__ import annotations

import shutil
from pathlib import Path
from typing import Any

from .directory_sha256 import directory_sha256
from .plan_two_asset import plan_two_asset
from .sha256_file import sha256_file
from .two_asset_names import two_asset_names
from .two_asset_sources import two_asset_sources


def pack_two_asset(
    export_prefix: Path,
    artifact_name: str,
    vocab: Path,
    output_dir: Path,
    export_record: Path | None,
    force: bool = False,
) -> list[dict[str, Any]]:
    """Pack a two-asset Core AI export and its vocabulary into output_dir.

    plan_two_asset runs every check first (record bar, halves, digest
    binding, Core AI function names and signatures, targets overlapping
    sources, one-asset export, present targets), so a refusal leaves
    output_dir and the sources as they were and raises what plan_two_asset
    raises. Then, with force, the present targets are removed, and each half
    is copied to its two_asset_names folder beside vocab.txt. Returns the
    manifest file entries, digested from the packed copies, in the order
    vocab.txt, embed, encode.
    """
    plan_two_asset(export_prefix, artifact_name, vocab, output_dir, export_record, force=force)
    names = two_asset_names(artifact_name)
    for target in (output_dir / name for name in ("vocab.txt", *names)):
        if target.is_dir() and not target.is_symlink():
            shutil.rmtree(target)
        elif target.exists() or target.is_symlink():
            target.unlink()
    output_dir.mkdir(parents=True, exist_ok=True)
    # Only the .aimodel directory is the asset; the files beside it (inputs,
    # engine outputs, stack samples) are lab records. symlinks=True keeps a
    # symlink a symlink, so directory_sha256 refuses it rather than the copy
    # following it out of the asset.
    for source, name in zip(two_asset_sources(export_prefix), names):
        shutil.copytree(source, output_dir / name, symlinks=True)
    shutil.copyfile(vocab, output_dir / "vocab.txt")
    return [
        {"path": "vocab.txt", "sha256": sha256_file(output_dir / "vocab.txt")},
        *(
            {"path": name, "sha256": directory_sha256(output_dir / name), "type": "aimodel_dir"}
            for name in names
        ),
    ]
