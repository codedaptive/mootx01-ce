import json


def definition(identity="moot_ping", **overrides):
    base = {
        "identity": identity,
        "name": identity,
        "lanes": ["mcp"],
        "effect": "read",
        "description": "Ping.",
        "intents": ["check"],
        "example": None,
        "input_schema": {"type": "object"},
        "output_schema": None,
        "provenance": "interface",
        "requires": [],
        "read_only": True,
        "destructive": False,
        "open_world": False,
    }
    return {key: value for key, value in {**base, **overrides}.items() if value is not ...}


FIRST_PARTY = {
    "provider_name": "moot",
    "contract_version": "1.3.0",
    "aria_supported_version": "2",
    "capabilities": ["recall"],
    "admitted_older": [{"contract_version": "1.2.0", "capability_digest": "abc"}],
}


def sources(*definitions, fragments=None, catalog=None):
    catalog = {"format": 1, "mcp": {}, "http": {}} if catalog is None else catalog
    files = {"Catalog/catalog.json": catalog}
    files.update({f"Catalog/operations/{d['identity']}.json": d for d in definitions})
    files.update({f"Catalog/fragments/{name}.json": value for name, value in (fragments or {}).items()})
    return {path: json.dumps(value).encode("utf-8") for path, value in files.items()}


def swift_literal_value(swift):
    rest = swift.split(" = ", 1)[1]
    hashes = rest[: len(rest) - len(rest.lstrip("#"))]
    assert rest[len(hashes):].startswith('"""\n')
    body = rest[len(hashes) + 4:]
    content = body[: body.index('"""' + hashes)]
    assert content.endswith("\n")
    assert "\\" + hashes not in content
    return hashes, content[:-1]
