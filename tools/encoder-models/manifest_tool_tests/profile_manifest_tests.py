"""build-all.sh's profile defaults against required_models."""

from __future__ import annotations

import subprocess
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from manifest_tool_tests.manifest_record_support import _PRINT_PROFILE
from required_models import MANIFESTS  # noqa: E402

_SCRIPT_DIR = Path(__file__).resolve().parent.parent


class BuildProfileManifestTests(unittest.TestCase):
    def test_profile_default_apple_manifest_matches_required_models(self) -> None:
        for profile, expected_model_id, apple_required in (
            ("arctic", "arctic-embed-s-w60", True),
            ("minilm", "minilm-l6-v2-w60", False),
            ("minilm-cross", "ms-marco-minilm-l6-cross-v1", True),
        ):
            with self.subTest(profile=profile):
                result = subprocess.run(
                    ["bash", "-c", _PRINT_PROFILE, "profile", profile, str(_SCRIPT_DIR)],
                    capture_output=True, text=True, check=True,
                )
                model_id, apple_manifest = result.stdout.splitlines()
                self.assertEqual(model_id, expected_model_id)
                expected = MANIFESTS.get((expected_model_id, "apple"))
                if apple_required:
                    self.assertIsNotNone(expected, f"missing Apple manifest for {expected_model_id}")
                if expected is not None:
                    self.assertEqual(Path(apple_manifest).name, expected)
