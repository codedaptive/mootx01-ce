"""Unit tests for the token-id split used by the encoder exporters."""

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from token_id_split import TokenIdSplit


# These hand-worked rows are ModelRuntimeKit's TokenIDSplit vectors.
VECTORS = [
    (TokenIdSplit.HI_LO, [0], [[0], [0]]),
    (TokenIdSplit.HI_LO, [255], [[0], [255]]),
    (TokenIdSplit.HI_LO, [256], [[1], [0]]),
    (TokenIdSplit.HI_LO, [119_546], [[466], [250]]),
    (TokenIdSplit.HI_LO, [250_001], [[976], [145]]),
    (TokenIdSplit.HI_LO, [524_287], [[2047], [255]]),
    (TokenIdSplit.HI_LO, [524_288], None),
    (TokenIdSplit.HI_LO, [-1], None),
    (TokenIdSplit.BASE64, [0], [[0], [0], [0]]),
    (TokenIdSplit.BASE64, [255], [[0], [3], [63]]),
    (TokenIdSplit.BASE64, [256], [[0], [4], [0]]),
    (TokenIdSplit.BASE64, [119_546], [[29], [11], [58]]),
    (TokenIdSplit.BASE64, [250_001], [[61], [2], [17]]),
    (TokenIdSplit.BASE64, [8_388_607], [[2047], [63], [63]]),
    (TokenIdSplit.BASE64, [8_388_608], None),
    (TokenIdSplit.BASE64, [-1], None),
    (TokenIdSplit.HI_LO, [0, 256, 119_546], [[0, 1, 466], [0, 0, 250]]),
    (TokenIdSplit.HI_LO, [1, 524_288], None),
]


@pytest.mark.parametrize("form,ids,planes", VECTORS + [
    (TokenIdSplit.HI_LO, [1, 1.5], None),
    (TokenIdSplit.BASE64, [1, "2"], None),
])
def test_digits(form, ids, planes):
    if planes is None:
        with pytest.raises(ValueError):
            form.digits(ids)
    else:
        assert form.digits(ids) == planes


@pytest.mark.parametrize("form,ids,planes", [row for row in VECTORS if row[2] is not None] + [
    (TokenIdSplit.HI_LO, range(0, 524_288, 257), None),
    (TokenIdSplit.BASE64, range(0, 8_388_608, 4093), None),
])
def test_join(form, ids, planes):
    if planes is None:
        planes = form.digits(ids)
    assert [form.join(digits) for digits in zip(*planes)] == list(ids)


@pytest.mark.parametrize("form,expected", [
    (TokenIdSplit.HI_LO, (256, 1)),
    (TokenIdSplit.BASE64, (4096, 64, 1)),
])
def test_divisors(form, expected):
    assert form.divisors == expected


@pytest.mark.parametrize("form,expected", [
    (TokenIdSplit.HI_LO, ("input_hi", "input_lo")),
    (TokenIdSplit.BASE64, ("input_high", "input_mid", "input_low")),
])
def test_input_names(form, expected):
    assert form.input_names == expected
