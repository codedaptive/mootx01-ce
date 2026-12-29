import json


def render_json(value):
    text = json.dumps(_sorted_keys(value), indent=2, separators=(",", ": "), ensure_ascii=False)
    return (text + "\n").encode("utf-8")


def _sorted_keys(value):
    if isinstance(value, dict):
        return {key: _sorted_keys(value[key]) for key in sorted(value, key=lambda key: key.encode("utf-8"))}
    if isinstance(value, list):
        return [_sorted_keys(item) for item in value]
    return value
