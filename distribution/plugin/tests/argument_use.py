"""ArgumentUse, the record of one argument object the catalog-parity tests
extract from a teaching file.

The name does not match test_*.py, so neither unittest discovery nor pytest
collects it as a test module.
"""
from typing import NamedTuple


class ArgumentUse(NamedTuple):
    """One argument object attributed to one tool at one file line.

    `obj` is the parsed markdown argument object; `span` is the teaching text
    the object came from, used by the census to prove coverage.
    """
    file: str
    line: int
    tool: str
    obj: dict
    span: str
