from .source_error import source_error
from .validate_definition import validate_definition


def collect_definitions(operations, has_first_party):
    errors, definitions, identities, names = [], [], {}, {}
    for file, definition in operations.items():
        errors += validate_definition(file, definition, has_first_party)
        if not isinstance(definition, dict):
            continue
        definitions.append((file, definition))
        identity = definition.get("identity")
        if isinstance(identity, str):
            first = identities.setdefault(identity, file)
            if first != file:
                errors.append(source_error(file, "identity", f"duplicate identity {identity!r} (also in {first})"))
        errors += _name_errors(file, definition, names)
    return definitions, errors


def _name_errors(file, definition, names):
    name, lanes = definition.get("name"), definition.get("lanes")
    if not isinstance(name, str) or not isinstance(lanes, list):
        return []
    errors = []
    for lane in (lane for lane in lanes if isinstance(lane, str)):
        first = names.setdefault((lane, name), file)
        if first != file:
            errors.append(source_error(file, "name", f"{name!r} used twice in lane {lane} (also in {first})"))
    return errors
