from .collect_definitions import collect_definitions
from .expand_fragments import expand_fragments
from .lane_outputs import lane_outputs
from .layout import CATALOG_FILE, FRAGMENTS_DIR, OPERATIONS_DIR
from .parse_json import parse_json
from .source_error import source_error
from .validate_catalog import validate_catalog

_SCHEMAS = ("input_schema", "output_schema")


def build_catalog(sources):
    parsed, errors = {}, []
    for file in sorted(sources):
        parsed[file], file_errors = parse_json(file, sources[file])
        errors += file_errors
    if errors:
        return {}, errors
    if CATALOG_FILE in parsed:
        headers, errors = validate_catalog(CATALOG_FILE, parsed[CATALOG_FILE])
    else:
        headers, errors = {}, [source_error(CATALOG_FILE, "", "missing file")]
    operations = {file: value for file, value in parsed.items() if file.startswith(f"{OPERATIONS_DIR}/")}
    definitions, definition_errors = collect_definitions(operations, "first_party" in headers)
    fragments = {
        file[len(FRAGMENTS_DIR) + 1:].removesuffix(".json"): value
        for file, value in parsed.items()
        if file.startswith(f"{FRAGMENTS_DIR}/")
    }
    roots = [(file, field, definition[field]) for file, definition in definitions for field in _SCHEMAS if field in definition]
    expanded, fragment_errors = expand_fragments(fragments, roots)
    errors += definition_errors + fragment_errors
    if errors:
        return {}, errors
    return lane_outputs(headers, [{**definition, **{field: expanded[(file, field)] for field in _SCHEMAS}}
                                  for file, definition in definitions]), []
