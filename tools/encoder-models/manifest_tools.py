#!/usr/bin/env python3
"""Manifest creation and fail-closed artifact verification for encoder models.

The entry point and import surface: `python3 manifest_tools.py <subcommand>`
(fetch-release.sh, build-all.sh) and
`import manifest_tools` / `from manifest_tools import ...` (export-coreai.py,
export-onnx.py, manifest_tool_tests/). Each name is defined in a module
of encoder_manifest/ beside this file.
"""

from __future__ import annotations

import sys
from pathlib import Path

# An isolated run (python3 -I manifest_tools.py) omits the script folder, so
# anchor the encoder_manifest import here.
sys.path.insert(0, str(Path(__file__).resolve().parent))

from encoder_manifest.artifact_digest import artifact_digest  # noqa: E402,F401
from encoder_manifest.asset_functions import asset_functions  # noqa: E402,F401
from encoder_manifest.classifier_coverage import classifier_coverage  # noqa: E402,F401
from encoder_manifest.classifier_identity import classifier_identity  # noqa: E402,F401
from encoder_manifest.cli_arguments import (  # noqa: E402,F401
    _add_classifier_record_fields,
    _add_cross_record_fields,
    _add_record_fields,
    _identity_from_args,
)
from encoder_manifest.constants import (  # noqa: E402,F401
    CLASSIFIER_COREAI_ASSET,
    CLASSIFIER_ONNX_GRAPH,
    CLASSIFIER_RECEIPT_SUFFIX,
    CLASSIFIER_TOKENIZER,
    DIRECTORY_HASH_ALGORITHM,
    DIRECTORY_HASH_DOMAIN,
    EMBED_ASSET_SUFFIX,
    EMBED_FUNCTION_PREFIX,
    ENCODE_ASSET_SUFFIX,
    ENCODE_FUNCTION_PREFIX,
    SHA256_RE,
    SHAPE_LADDER,
)
from encoder_manifest.check_export_bar import check_export_bar  # noqa: E402,F401
from encoder_manifest.check_function_names import check_function_names  # noqa: E402,F401
from encoder_manifest.check_function_signatures import check_function_signatures  # noqa: E402,F401
from encoder_manifest.check_pack_overlap import check_pack_overlap  # noqa: E402,F401
from encoder_manifest.check_private_paths import check_private_paths  # noqa: E402,F401
from encoder_manifest.check_tokenizer_hash import check_tokenizer_hash  # noqa: E402,F401
from encoder_manifest.cross_identity import cross_identity  # noqa: E402,F401
from encoder_manifest.directory_sha256 import directory_sha256  # noqa: E402,F401
from encoder_manifest.export_bar_error import ExportBarError  # noqa: E402,F401
from encoder_manifest.load_manifest import load_manifest  # noqa: E402,F401
from encoder_manifest.main import _main  # noqa: E402,F401
from encoder_manifest.manifest_error import ManifestError  # noqa: E402,F401
from encoder_manifest.onnx_export_plan import onnx_export_plan  # noqa: E402,F401
from encoder_manifest.pack_file_tarball import pack_file_tarball  # noqa: E402,F401
from encoder_manifest.pack_onnx_tarball import pack_onnx_tarball  # noqa: E402,F401
from encoder_manifest.pack_two_asset import pack_two_asset  # noqa: E402,F401
from encoder_manifest.plan_two_asset import plan_two_asset  # noqa: E402,F401
from encoder_manifest.rewrite_external_locations import rewrite_external_locations  # noqa: E402,F401
from encoder_manifest.record_two_asset import record_two_asset  # noqa: E402,F401
from encoder_manifest.release_asset_id import release_asset_id  # noqa: E402,F401
from encoder_manifest.sha256_file import sha256_file  # noqa: E402,F401
from encoder_manifest.shape_size import shape_size  # noqa: E402,F401
from encoder_manifest.two_asset_artifact import two_asset_artifact  # noqa: E402,F401
from encoder_manifest.two_asset_manifest import two_asset_manifest  # noqa: E402,F401
from encoder_manifest.two_asset_names import two_asset_names  # noqa: E402,F401
from encoder_manifest.two_asset_sources import two_asset_sources  # noqa: E402,F401
from encoder_manifest.validate_coverage import _file_entries, validate_coverage  # noqa: E402,F401
from encoder_manifest.validate_identity import validate_identity  # noqa: E402,F401
from encoder_manifest.verify_imported_graph import verify_imported_graph  # noqa: E402,F401
from encoder_manifest.verify_onnx_source import verify_onnx_source  # noqa: E402,F401
from encoder_manifest.verify_classifier_files import verify_classifier_files  # noqa: E402,F401
from encoder_manifest.verify_manifest_files import verify_manifest_files  # noqa: E402,F401
from encoder_manifest.verify_package_files import verify_package_files  # noqa: E402,F401
from encoder_manifest.write_manifest import write_manifest  # noqa: E402,F401


if __name__ == "__main__":
    raise SystemExit(_main())
