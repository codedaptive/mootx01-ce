from __future__ import annotations

from pathlib import Path
from typing import Any

from .asset_functions import asset_functions
from .check_export_bar import check_export_bar
from .check_function_names import check_function_names
from .check_function_signatures import check_function_signatures
from .check_pack_overlap import check_pack_overlap
from .directory_sha256 import directory_sha256
from .load_export_record import load_export_record
from .manifest_error import ManifestError
from .sha256_file import sha256_file
from .two_asset_names import two_asset_names
from .two_asset_sources import two_asset_sources


def _exists(path: Path) -> bool:
    return path.exists() or path.is_symlink()


def plan_two_asset(
    export_prefix: Path,
    artifact_name: str,
    vocab: Path,
    output_dir: Path,
    export_record: Path | None,
    force: bool = False,
) -> list[dict[str, Any]]:
    """Run every check of a two-asset pack and return its entries, writing nothing.

    The halves are read from two_asset_sources(export_prefix), and each
    half's Core AI functions once with asset_functions. The checks run in
    this order: export_record meets check_export_bar; both halves are found;
    the record's asset digests are the halves' directory digests; the
    halves' functions pass check_function_names and then
    check_function_signatures; check_pack_overlap finds no source (the
    halves, vocab, export_record) equal to, above or inside a target
    (vocab.txt and the two two_asset_names folders in output_dir), even with
    force; output_dir holds no one-asset `<A>.aimodel` (even with force);
    and, without force, no target is present.

    Returns the manifest file entries pack_two_asset would write, digested
    from vocab and the source halves, in the order vocab.txt, embed, encode.
    Raises ExportBarError for a missing, unreadable or failing record or one
    whose asset digests are not the halves', and ManifestError for a missing
    half (named by its export-layout path), Core AI unavailable, function
    names off the ladder, a function signature off the spec, a target that
    overlaps a source, a one-asset export, or a present target without force.
    """
    # A record that misses its bar is refused before the halves are looked
    # for; the digest match needs the halves, so it is a second pass.
    record = load_export_record(export_record)
    check_export_bar(record)
    sources = two_asset_sources(export_prefix)
    digests = (directory_sha256(sources[0]), directory_sha256(sources[1]))
    check_export_bar(record, digests)
    embed, encode = asset_functions(sources[0]), asset_functions(sources[1])
    check_function_names(embed.keys(), encode.keys())
    check_function_signatures(embed, encode)
    names = two_asset_names(artifact_name)
    targets = tuple(output_dir / name for name in ("vocab.txt", *names))
    # Runs whatever force says: pack_two_asset's force removes the targets,
    # which must never be, hold or sit inside a source. export_record is a
    # path here, since load_export_record refuses None.
    check_pack_overlap((*sources, vocab, export_record), targets)
    # A one-asset export left beside the pair would ship without a manifest
    # entry; it is the operator's to remove, so the pack refuses rather than delete it.
    single = output_dir / f"{artifact_name}.aimodel"
    if _exists(single):
        raise ManifestError(f"one-asset export present beside the pair (remove it first): {single}")
    present = [target for target in targets if _exists(target)]
    if present and not force:
        raise ManifestError(f"pack target already exists (use --force to replace): {present[0]}")
    return [
        {"path": "vocab.txt", "sha256": sha256_file(vocab)},
        *({"path": name, "sha256": digest, "type": "aimodel_dir"} for name, digest in zip(names, digests)),
    ]
