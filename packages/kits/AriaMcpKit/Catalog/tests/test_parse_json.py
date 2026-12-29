import pytest

from catalog_generator.parse_json import parse_json


@pytest.mark.parametrize("data, value, errors", [
    (b'{"a": [1, -2, true]}', {"a": [1, -2, True]}, []),
    (b'{"a": {"b": [3, 1.0]}}', None, ["f.json: a.b[1]: non-integer number 1.0"]),
    (b'{"n": 1e3}', None, ["f.json: n: non-integer number 1e3"]),
    (b'[NaN]', None, ["f.json: [0]: non-integer number NaN"]),
])
def test_parse_json(data, value, errors):
    parsed, found = parse_json("f.json", data)
    assert found == errors
    if value is not None:
        assert parsed == value


def test_parse_json_invalid():
    parsed, found = parse_json("f.json", b'{"a": ')
    assert parsed is None
    assert len(found) == 1 and found[0].startswith("f.json: (root): invalid JSON: ")
