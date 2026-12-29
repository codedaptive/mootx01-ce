"""The recursive argument-key check against each tool's inputSchema, for the
catalog-parity tests.

The name does not match test_*.py, so neither unittest discovery nor pytest
collects it as a test module.
"""
from argument_uses import _argument_uses


def _expand_schema(schema, root: dict) -> list[dict]:
    """Flatten a JSON schema node into the plain object schemas it may denote,
    following `$ref` (local `#/$defs/...`), `oneOf`, `anyOf` and `allOf`."""
    if not isinstance(schema, dict):
        return []
    if "$ref" in schema:
        target = root
        for part in schema["$ref"].lstrip("#/").split("/"):
            target = target.get(part, {}) if isinstance(target, dict) else {}
        return _expand_schema(target, root)
    out = [schema]
    for combinator in ("oneOf", "anyOf", "allOf"):
        for branch in schema.get(combinator, []) or []:
            out.extend(_expand_schema(branch, root))
    return out


def _unknown_keys(value, schemas: list[dict], root: dict, prefix: str) -> list[str]:
    """Return dotted paths of keys in `value` that none of `schemas` declares.

    Objects are checked against the union of `properties` across the candidate
    schemas; a value whose schemas declare no properties is unconstrained.
    Array items are checked against the union of `items` schemas.
    """
    unknown = []
    if isinstance(value, dict):
        declared = {}
        for s in schemas:
            for key, sub in (s.get("properties") or {}).items():
                declared.setdefault(key, []).append(sub)
        if not declared:
            return unknown
        for key, child in value.items():
            path = f"{prefix}.{key}" if prefix else key
            if key not in declared:
                unknown.append(path)
                continue
            subs = [x for sub in declared[key] for x in _expand_schema(sub, root)]
            unknown.extend(_unknown_keys(child, subs, root, path))
    elif isinstance(value, list):
        items = [x for s in schemas for x in _expand_schema(s.get("items"), root)]
        for i, child in enumerate(value):
            unknown.extend(_unknown_keys(child, items, root, f"{prefix}[{i}]"))
    return unknown


def _argument_key_failures(path: str, catalogs: dict[str, dict]) -> list[str]:
    """Check every argument key extracted from `path` against each catalog of
    {port label: catalog}, recursively through nested objects and arrays.

    Returns failure strings: extraction errors, tools absent from a catalog,
    and key paths absent from the tool's inputSchema. Empty means clean.
    """
    failures = []
    for port, catalog in catalogs.items():
        uses, errors = _argument_uses(path, catalog)
        failures.extend(f"{port}: {e}" for e in errors)
        for use in uses:
            entry = catalog.get(use.tool)
            if entry is None:
                failures.append(f"{use.file}:{use.line}: tool '{use.tool}' is not in the {port} catalog")
                continue
            schema = entry.get("inputSchema") or entry.get("input_schema") or {}
            for key_path in _unknown_keys(use.obj, _expand_schema(schema, schema), schema, ""):
                failures.append(
                    f"{use.file}:{use.line}: tool '{use.tool}' argument key '{key_path}' "
                    f"not in {port} inputSchema.properties")
    return failures
