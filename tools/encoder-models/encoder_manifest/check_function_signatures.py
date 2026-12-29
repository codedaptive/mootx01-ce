from __future__ import annotations

from .constants import EMBED_FUNCTION_PREFIX, ENCODE_FUNCTION_PREFIX, SHAPE_LADDER
from .manifest_error import ManifestError
from .shape_size import shape_size

_Signature = tuple[list[tuple[str, str]], list[tuple[str, str]]]

# MiniLM's hidden width, which CROSSENCODER_SPEC 5.11 fixes for the
# embeddings tensor the embed program hands the encode program.
_HIDDEN_WIDTH = 384


def _tensor(*dims: int) -> str:
    # Core AI 1.0.0 renders a float16 tensor type this way, with U+00D7 and a
    # space each side between dimensions, as read from the real handed pair.
    return "NDArray (Float16, " + " × ".join(map(str, dims)) + ")"


def _check(asset: str, function: str, part: str, want: list[tuple[str, str]], have: list[tuple[str, str]]) -> None:
    # Sorted lists, not sets: order is free, but a duplicate or extra fails.
    if sorted(have) != sorted(want):
        raise ManifestError(f"{asset} asset function {function} {part} are not {want!r}: have {have!r}")


def check_function_signatures(embed: dict[str, _Signature], encode: dict[str, _Signature]) -> None:
    """Refuse a pair whose functions do not carry the ladder's tensor signatures.

    embed and encode map function names to (inputs, outputs) as
    asset_functions returns them; check_function_names has already found
    every ladder name in each. For each SHAPE_LADDER shape (B rows, L
    length), CROSSENCODER_SPEC 5.11 and CorpusKit's CoreAIPairInference,
    which binds these names, need embed_<shape> to take exactly input_hi,
    input_lo and token_type_ids, each float16 B × L, and give exactly
    embeddings, float16 B × 384 × 1 × L; and encode_<shape> to take exactly
    embeddings (that tensor) and attention_mask, float16 B × L, and give
    exactly logits, float16 B. Input order is free. Raises ManifestError
    naming the asset, the function, and the wanted and present signature.
    """
    for shape in SHAPE_LADDER:
        rows, length = shape_size(shape)
        tokens = _tensor(rows, length)
        embeddings = ("embeddings", _tensor(rows, _HIDDEN_WIDTH, 1, length))
        for asset, function, signatures, inputs, outputs in (
            ("embed", EMBED_FUNCTION_PREFIX + shape, embed,
             [(name, tokens) for name in ("input_hi", "input_lo", "token_type_ids")], [embeddings]),
            ("encode", ENCODE_FUNCTION_PREFIX + shape, encode,
             [embeddings, ("attention_mask", tokens)], [("logits", _tensor(rows))]),
        ):
            have_inputs, have_outputs = signatures[function]
            _check(asset, function, "inputs", inputs, have_inputs)
            _check(asset, function, "outputs", outputs, have_outputs)
