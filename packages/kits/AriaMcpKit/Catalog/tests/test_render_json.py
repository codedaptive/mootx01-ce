import pytest

from catalog_generator.render_json import render_json


@pytest.mark.parametrize("value, text", [
    ({"b": 1, "a": [{"d": None, "c": True}]},
     '{\n  "a": [\n    {\n      "c": true,\n      "d": null\n    }\n  ],\n  "b": 1\n}\n'),
    ({"\U0001F600": 1, "\uffff": 2, "Z": 3, "a": 4}, '{\n  "Z": 3,\n  "a": 4,\n  "\uffff": 2,\n  "\U0001F600": 1\n}\n'),
    ({"é": "ü", "e": []}, '{\n  "e": [],\n  "é": "ü"\n}\n'),
    ([], "[]\n"),
])
def test_render_json(value, text):
    assert render_json(value) == text.encode("utf-8")
