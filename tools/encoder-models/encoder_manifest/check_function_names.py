from __future__ import annotations

from typing import Iterable

from .constants import EMBED_FUNCTION_PREFIX, ENCODE_FUNCTION_PREFIX, SHAPE_LADDER
from .manifest_error import ManifestError


def check_function_names(embed_names: Iterable[str], encode_names: Iterable[str]) -> None:
    """Refuse a pair whose assets do not carry exactly the ladder's functions.

    CROSSENCODER_SPEC 5.11 gives each asset one entrypoint per shape behind
    its prefix, so the embed asset must hold exactly EMBED_FUNCTION_PREFIX +
    each SHAPE_LADDER name and the encode asset exactly ENCODE_FUNCTION_PREFIX
    + each, in any order. The exactness is that rule's; CorpusKit's loader
    chains embed_<shape> into encode_<shape> and needs only every shape
    present in both assets. Raises ManifestError naming the asset and its
    missing and extra function names.
    """
    for asset, prefix, names in (("embed", EMBED_FUNCTION_PREFIX, embed_names),
                                 ("encode", ENCODE_FUNCTION_PREFIX, encode_names)):
        want = {prefix + shape for shape in SHAPE_LADDER}
        have = set(names)
        if have != want:
            raise ManifestError(f"{asset} asset functions are not {sorted(want)!r}: "
                                f"missing {sorted(want - have)!r}, extra {sorted(have - want)!r}")
