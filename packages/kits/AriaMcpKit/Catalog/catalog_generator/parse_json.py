import json

from .field_path import field_path
from .source_error import source_error


class _NonInteger:
    def __init__(self, text):
        self.text = text


def parse_json(file, data):
    try:
        value = json.loads(data, parse_float=_NonInteger, parse_constant=_NonInteger)
    except ValueError as error:
        return None, [source_error(file, "", f"invalid JSON: {error}")]
    return value, list(_non_integers(file, "", value))


def _non_integers(file, path, value):
    if isinstance(value, _NonInteger):
        yield source_error(file, path, f"non-integer number {value.text}")
    elif isinstance(value, dict):
        for key, item in value.items():
            yield from _non_integers(file, field_path(path, key), item)
    elif isinstance(value, list):
        for index, item in enumerate(value):
            yield from _non_integers(file, field_path(path, index), item)
