from .check_fields import check_fields
from .field_path import field_path
from .source_error import source_error

_TOP = {"format": "integer", "mcp": "object", "http": "object"}
_TOP_OPTIONAL = {"first_party": "object"}
_FIRST_PARTY = {
    "provider_name": "string",
    "contract_version": "string",
    "aria_supported_version": "string",
    "capabilities": "strings",
    "admitted_older": "array",
}
_OLDER = {"contract_version": "string", "capability_digest": "string"}


def validate_catalog(file, catalog):
    if not isinstance(catalog, dict):
        return {}, [source_error(file, "", "must be an object")]
    errors = check_fields(file, "", catalog, _TOP, _TOP_OPTIONAL)
    if type(catalog.get("format")) is int and catalog["format"] != 1:
        errors.append(source_error(file, "format", "must be 1"))
    headers = {lane: catalog[lane] for lane in ("mcp", "http", "first_party") if isinstance(catalog.get(lane), dict)}
    for lane in ("mcp", "http"):
        errors += check_fields(file, lane, headers.get(lane, {}), {})
    if "first_party" in headers:
        errors += _first_party_errors(file, headers["first_party"])
    return headers, errors


def _first_party_errors(file, header):
    errors = check_fields(file, "first_party", header, _FIRST_PARTY)
    older = header.get("admitted_older")
    for index, entry in enumerate(older if isinstance(older, list) else []):
        path = field_path("first_party.admitted_older", index)
        if isinstance(entry, dict):
            errors += check_fields(file, path, entry, _OLDER)
        else:
            errors.append(source_error(file, path, "must be an object"))
    return errors
