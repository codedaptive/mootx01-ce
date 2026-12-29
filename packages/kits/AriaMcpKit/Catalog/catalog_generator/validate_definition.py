from .check_fields import check_fields
from .field_path import field_path
from .layout import LANES
from .source_error import source_error

_REQUIRED = {
    "identity": "string",
    "name": "string",
    "lanes": "strings",
    "effect": frozenset({"read", "write"}),
    "description": "string",
    "intents": "strings",
    "example": "any",
    "input_schema": "object",
    "output_schema": "object_or_null",
    "provenance": frozenset({"interface", "federation", "recipe", "vault", "community", "product"}),
    "requires": "strings",
    "read_only": "boolean",
    "destructive": "boolean",
    "open_world": "boolean",
}
_OPTIONAL = {"lens_lane_order": "integer"}
_CAPABILITIES = {"vault"}


def validate_definition(file, definition, has_first_party):
    if not isinstance(definition, dict):
        return [source_error(file, "", "must be an object")]
    errors = check_fields(file, "", definition, _REQUIRED, _OPTIONAL)
    identity = definition.get("identity")
    stem = file.rsplit("/", 1)[-1].removesuffix(".json")
    if isinstance(identity, str) and identity != stem:
        errors.append(source_error(file, "identity", f"{identity!r} does not match the file name {stem!r}"))
    if definition.get("read_only") is True and definition.get("effect") == "write":
        errors.append(source_error(file, "effect", "a read-only definition must have effect read"))
    errors += _member_errors(file, "requires", definition.get("requires"), _CAPABILITIES, "capability")
    return errors + _lane_errors(file, definition, has_first_party)


def _lane_errors(file, definition, has_first_party):
    lanes = definition.get("lanes")
    if not isinstance(lanes, list):
        return []
    errors = _member_errors(file, "lanes", lanes, LANES, "lane")
    if not lanes:
        errors.append(source_error(file, "lanes", "empty"))
    if "http" in lanes and definition.get("read_only") is not True:
        errors.append(source_error(file, "read_only", "an http definition must be read-only"))
    if "first_party" in lanes and not has_first_party:
        errors.append(source_error(file, "lanes", "first_party definition without a first_party header"))
    return errors


def _member_errors(file, field, values, known, noun):
    if not isinstance(values, list):
        return []
    return [
        source_error(file, field_path(field, index), f"unknown {noun} {value!r}")
        for index, value in enumerate(values)
        if isinstance(value, str) and value not in known
    ]
