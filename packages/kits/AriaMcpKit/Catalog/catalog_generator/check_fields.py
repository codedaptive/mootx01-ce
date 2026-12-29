from .field_path import field_path
from .source_error import source_error

_KINDS = {
    "string": (lambda v: isinstance(v, str), "a string"),
    "strings": (lambda v: isinstance(v, list) and all(isinstance(x, str) for x in v), "an array of strings"),
    "array": (lambda v: isinstance(v, list), "an array"),
    "boolean": (lambda v: isinstance(v, bool), "true or false"),
    "integer": (lambda v: isinstance(v, int) and not isinstance(v, bool), "an integer"),
    "object": (lambda v: isinstance(v, dict), "an object"),
    "object_or_null": (lambda v: v is None or isinstance(v, dict), "an object or null"),
    "any": (lambda v: True, "any value"),
}


def check_fields(file, path, obj, required, optional=None):
    optional = optional or {}
    errors = [source_error(file, field_path(path, key), "missing field") for key in required if key not in obj]
    for key, value in obj.items():
        kind = required.get(key, optional.get(key))
        if kind is None:
            errors.append(source_error(file, field_path(path, key), "unknown field"))
            continue
        mismatch = _mismatch(kind, value)
        if mismatch:
            errors.append(source_error(file, field_path(path, key), mismatch))
    return errors


def _mismatch(kind, value):
    if isinstance(kind, frozenset):
        if isinstance(value, str) and value in kind:
            return None
        return f"must be one of {', '.join(sorted(kind))}"
    test, wanted = _KINDS[kind]
    return None if test(value) else f"must be {wanted}"
