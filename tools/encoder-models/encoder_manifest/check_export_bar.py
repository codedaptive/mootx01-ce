from __future__ import annotations

from collections import Counter
from typing import Any

from .constants import SHAPE_LADDER
from .export_bar_error import ExportBarError

# The record lists the bare SHAPE_LADDER names, as export-coreai.py wrote them.
# CROSSENCODER_SPEC 5.11: each asset carries one entrypoint per shape behind
# its embed_ / encode_ prefix.


def _check_entrypoints(record: dict[str, Any]) -> list[str]:
    entrypoints = record.get("entrypoints")
    if not isinstance(entrypoints, list) or not all(isinstance(n, str) for n in entrypoints):
        raise ExportBarError("export record entrypoints must be a list of names")
    if len(entrypoints) != len(SHAPE_LADDER) or set(entrypoints) != set(SHAPE_LADDER):
        raise ExportBarError(f"export record entrypoints {entrypoints!r} are not the six shapes {list(SHAPE_LADDER)!r}, each once")
    checks = record.get("checks")
    if not isinstance(checks, list) or not all(isinstance(c, dict) for c in checks):
        raise ExportBarError("export record checks must be a list of objects")
    # The rows are matched before any verdict is read: a second row for a
    # shape, passing or failing, or a row for a shape outside the ladder,
    # leaves it unclear which measurement is the export's.
    counts = Counter(check.get("entrypoint") for check in checks)
    missing = [name for name in SHAPE_LADDER if counts[name] == 0]
    duplicated = [name for name in SHAPE_LADDER if counts[name] > 1]
    extra = [name for name in counts if name not in SHAPE_LADDER]
    if missing or duplicated or extra:
        raise ExportBarError(f"export record checks must hold one row per shape {list(SHAPE_LADDER)!r}: "
                             f"missing {missing!r}, duplicated {duplicated!r}, extra {extra!r}")
    by_name = {check["entrypoint"]: check for check in checks}
    for name in entrypoints:
        # The verdict is read as export-coreai recorded it where it measured
        # (every row finite and the fp16 pair's top-1 equal to float32's
        # top-1); re-deriving it here could disagree with the exporter.
        if by_name[name].get("passed") is not True:
            raise ExportBarError(f"entrypoint {name!r} is not recorded passed")
    return entrypoints


def _check_digests(record: dict[str, Any], digests: tuple[str, str]) -> None:
    # The record must measure these files: its asset digests are the halves'.
    recorded = record.get("asset_sha256")
    if not isinstance(recorded, dict):
        raise ExportBarError("export record has no asset_sha256 for the embed and encode halves")
    for half, want in zip(("embed", "encode"), digests):
        if recorded.get(half) != want:
            raise ExportBarError(f"export record {half} sha256 {recorded.get(half)!r} is not the asset's {want}")


def _output_name(output: Any) -> str:
    # export-coreai.py records output as {name: [dims..., dtype]}; the manifest
    # names only the output, so a one-key dict gives its key. A bare name is
    # taken as it is.
    if isinstance(output, dict) and len(output) == 1:
        (output,) = output
    if not isinstance(output, str) or not output:
        raise ExportBarError("export record output must be a non-empty name or a one-key object")
    return output


def check_export_bar(record: dict[str, Any], digests: tuple[str, str] | None = None) -> dict[str, Any]:
    """Return the manifest's ext.coreai_export block for a pair that meets its bar.

    record is export-coreai.py's .export.json shape, measured on the chained
    embed then encode path. Fields read: kind must be "cross-encoder" (no
    other bar is defined for a pair); dtype must be "float16"; entrypoints
    must be exactly the six SHAPE_LADDER names, each once, in any order;
    checks must hold exactly one row per SHAPE_LADDER name and no other
    names, and each row's recorded passed must be True; the top-level
    passed must be True; max_abs_diff must be a number; output is a name or a
    one-key object. With digests (embed, encode), asset_sha256 must map embed
    and encode to them, so the record is for those files. Other keys are
    ignored. Recorded values are returned as they are, never recomputed.

    Returns {dtype, shapes (record order), output, max_abs_diff} plus
    coreai_torch and coreai_core when recorded. Raises ExportBarError for a
    missing field or a pair that misses the bar.
    """
    if record.get("kind") != "cross-encoder":
        raise ExportBarError(f"export record kind {record.get('kind')!r} has no two-asset bar; only cross-encoder")
    # The bar compares an fp16 export against float32, so only a float16 record is measured by it.
    if record.get("dtype") != "float16":
        raise ExportBarError(f"export record dtype {record.get('dtype')!r} is not float16")
    entrypoints = _check_entrypoints(record)
    if record.get("passed") is not True:
        raise ExportBarError("export record is not recorded passed")
    diff = record.get("max_abs_diff")
    if not isinstance(diff, (int, float)) or isinstance(diff, bool):
        raise ExportBarError("export record has no recorded max_abs_diff")
    if digests is not None:
        _check_digests(record, digests)
    block: dict[str, Any] = {"dtype": record["dtype"], "shapes": entrypoints,
                             "output": _output_name(record.get("output")), "max_abs_diff": diff}
    # The toolchain versions describe the pair's own export, so they are kept
    # only when that export recorded them.
    for key in ("coreai_torch", "coreai_core"):
        if key in record:
            block[key] = record[key]
    return block
