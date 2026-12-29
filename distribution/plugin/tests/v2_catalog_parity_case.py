"""V2CatalogParityCase, the shared base of the two TestV2CatalogParity halves.

The name does not match test_*.py, so neither unittest discovery nor pytest
collects it as a test module.
"""
import unittest

from catalog_support import _extract_moot_tool_names, _load_catalog, _teaching_text


class V2CatalogParityCase(unittest.TestCase):
    """Loads both port catalogs and the teaching text once per class for the
    two halves of TestV2CatalogParity (test_v2_catalog_parity.py and
    test_v2_catalog_mutations.py)."""

    @classmethod
    def setUpClass(cls):
        cls.swift_catalog = _load_catalog("swift_tools_list.json")
        cls.rust_catalog = _load_catalog("rust_tools_list.json")
        cls.catalogs = {"swift": cls.swift_catalog, "rust": cls.rust_catalog}
        cls.text = _teaching_text()
        cls.tool_names = _extract_moot_tool_names(cls.text)
