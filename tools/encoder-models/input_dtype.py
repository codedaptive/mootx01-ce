"""The dtype name of one ONNX export graph input.

Every token-classifier input (the Float16 token-id digit planes and the mask) and every `attention_mask` is float16:
the Neural Engine refuses int32 inputs for the token classifier, and the mask is float16 in every kind. The encoder's
and cross encoder's `input_ids` and `token_type_ids` are int32, because ONNX's lookup takes int32 or int64 indices.
"""
from __future__ import annotations


def input_dtype(kind: str, name: str) -> str:
    """The dtype of one graph input: every token-classifier input and every mask is float16, other ids int32."""
    return "float16" if kind == "token-classifier" or name == "attention_mask" else "int32"
