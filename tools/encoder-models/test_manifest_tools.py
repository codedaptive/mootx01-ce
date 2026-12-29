#!/usr/bin/env python3
"""Offline tests for encoder artifact manifest coverage and digest gates.

The entry `make test-encoder-tools` runs; the TestCase classes live in
manifest_tool_tests/, one module per behaviour, and are imported here so
`unittest.main()` runs every one of them.
"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

# Isolated Python omits the script folder, so anchor the local module import here.
sys.path.insert(0, str(Path(__file__).resolve().parent))

from manifest_tool_tests.classifier_manifest_tests import ClassifierManifestTests  # noqa: E402,F401
from manifest_tool_tests.cli_subcommand_tests import (  # noqa: E402,F401
    CheckAppleVocabSubcommandTests,
    ImportOnnxSourceScriptTests,
    PackOnnxSubcommandTests,
    VerifyCrossSubcommandTests,
)
from manifest_tool_tests.cross_encoder_manifest_parity_tests import (  # noqa: E402,F401
    CrossEncoderManifestParityTests,
)
from manifest_tool_tests.fetch_release.fetch_release_download_tests import FetchReleaseDownloadTests  # noqa: E402,F401
from manifest_tool_tests.release_asset_id_tests import ReleaseAssetIdTests  # noqa: E402,F401
from manifest_tool_tests.manifest_tools_tests import ManifestToolsTests  # noqa: E402,F401
from manifest_tool_tests.models_json_tests import ModelsJsonTests  # noqa: E402,F401
from manifest_tool_tests.onnx_graph_tests import OnnxGraphTests  # noqa: E402,F401
from manifest_tool_tests.onnx_source_tests import OnnxSourceTests  # noqa: E402,F401
from manifest_tool_tests.onnx_tarball_tests import OnnxTarballTests  # noqa: E402,F401
from manifest_tool_tests.package_manifest_tests import PackageManifestTests  # noqa: E402,F401
from manifest_tool_tests.private_paths_tests import PrivatePathsTests  # noqa: E402,F401
from manifest_tool_tests.profile_manifest_tests import BuildProfileManifestTests  # noqa: E402,F401
from manifest_tool_tests.two_asset_tests import TwoAssetTests  # noqa: E402,F401
from manifest_tool_tests.two_asset_pipeline_tests import TwoAssetPipelineTests  # noqa: E402,F401
from manifest_tool_tests.required_models_tests import (  # noqa: E402,F401
    InstallerPinParityTests,
    RequiredModelsBlockLintTests,
)


if __name__ == "__main__":
    unittest.main()
