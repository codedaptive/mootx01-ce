"""checked_keys_by_file: the argument keys the schema check reads from each
teaching file, for the catalog-parity census.

The name does not match test_*.py, so neither unittest discovery nor pytest
collects it as a test module.
"""
import os

from argument_uses import _argument_uses
from catalog_support import _TEACHING_FILES, _load_catalog


def checked_keys_by_file(paths=None, catalog=None) -> dict[str, dict[str, list[str]]]:
    """Return {file basename: {tool name: sorted distinct top-level keys}} for
    the argument keys the schema check reads from each teaching file."""
    catalog = catalog if catalog is not None else _load_catalog("swift_tools_list.json")
    report = {}
    for path in (paths or _TEACHING_FILES):
        uses, _ = _argument_uses(path, catalog)
        per_tool = report.setdefault(os.path.basename(path), {})
        for use in uses:
            per_tool[use.tool] = sorted(set(per_tool.get(use.tool, [])) | set(use.obj.keys()))
    return report
