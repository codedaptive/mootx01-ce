"""Input dtypes for each ONNX exporter graph kind."""

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from input_dtype import input_dtype


@pytest.mark.parametrize("kind,name,expected", [
    ("token-classifier", "input_high", "float16"),
    ("token-classifier", "input_mid", "float16"),
    ("token-classifier", "input_low", "float16"),
    ("token-classifier", "attention_mask", "float16"),
    ("encoder", "input_ids", "int32"),
    ("encoder", "attention_mask", "float16"),
    ("cross-encoder", "input_ids", "int32"),
    ("cross-encoder", "attention_mask", "float16"),
    ("cross-encoder", "token_type_ids", "int32"),
])
def test_input_dtype(kind, name, expected):
    assert input_dtype(kind, name) == expected
