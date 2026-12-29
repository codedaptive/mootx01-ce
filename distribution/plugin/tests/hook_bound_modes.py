"""The hooks.json mode binding for the catalog-parity tests.

The name does not match test_*.py, so neither unittest discovery nor pytest
collects it as a test module.
"""
import json
import os
import shlex

from catalog_support import _MATCHER_TOOL


def _hook_bound_modes(hooks_json_path: str) -> dict[str, str]:
    """Return {mode word: tool name} for every hooks.json entry whose matcher
    ends in `__moot_<name>` and whose command runs `moot_hooks.py <mode>`.

    hooks.json is read with json.load; the matcher and command values are
    plain strings and are inspected as strings.
    """
    with open(hooks_json_path, encoding="utf-8") as f:
        hooks = json.load(f)
    bound = {}
    for entries in hooks.get("hooks", {}).values():
        for entry in entries:
            tm = _MATCHER_TOOL.search(entry.get("matcher", ""))
            if not tm:
                continue
            for hook in entry.get("hooks", []):
                parts = shlex.split(hook.get("command", ""))
                for i, part in enumerate(parts[:-1]):
                    if os.path.basename(part) == "moot_hooks.py":
                        bound[parts[i + 1]] = tm.group(1)
    return bound
