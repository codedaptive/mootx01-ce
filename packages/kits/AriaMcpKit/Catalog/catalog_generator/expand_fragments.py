from .field_path import field_path
from .layout import FRAGMENTS_DIR
from .source_error import source_error


def expand_fragments(fragments, roots):
    errors, done = [], {}

    def walk(value, file, path, stack):
        if isinstance(value, list):
            return [walk(item, file, field_path(path, index), stack) for index, item in enumerate(value)]
        if not isinstance(value, dict):
            return value
        if "$fragment" not in value:
            return {key: walk(item, file, field_path(path, key), stack) for key, item in value.items()}
        name = value["$fragment"]
        if len(value) != 1 or not isinstance(name, str):
            errors.append(source_error(file, path, "$fragment must be the only key, with a string value"))
            return None
        if name not in fragments:
            errors.append(source_error(file, path, f"missing fragment {name!r}"))
            return None
        if name in stack:
            cycle = " -> ".join((*stack[stack.index(name):], name))
            errors.append(source_error(file, path, f"fragment cycle {cycle}"))
            return None
        if name not in done:
            done[name] = walk(fragments[name], f"{FRAGMENTS_DIR}/{name}.json", "", (*stack, name))
        return done[name]

    expanded = {(file, field): walk(value, file, field, ()) for file, field, value in roots}
    errors += [
        source_error(f"{FRAGMENTS_DIR}/{name}.json", "", "used by no definition")
        for name in sorted(fragments)
        if name not in done
    ]
    return expanded, errors
