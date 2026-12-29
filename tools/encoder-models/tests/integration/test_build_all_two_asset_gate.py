import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

_SCRIPT_DIR = Path(__file__).resolve().parents[2]


class BuildAllTwoAssetGateTests(unittest.TestCase):
    def test_two_asset_profile_without_export_exits_2_before_any_export(self) -> None:
        for profile in ("arctic", "minilm-cross"):
            with self.subTest(profile=profile), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                marker = root / "coreai-ran"
                stub = root / "coreai-python"
                stub.write_text(f'#!/bin/sh\ntouch "{marker}"\nexit 0\n')
                stub.chmod(0o755)
                source = root / "src"
                source.mkdir()
                result = subprocess.run(
                    ["bash", str(_SCRIPT_DIR / "build-all.sh"), "--profile", profile,
                     "--output-root", str(root / "out"), "--source-dir", str(source)],
                    capture_output=True, text=True,
                    env={**os.environ, "COREAI_PYTHON": str(stub), "PYTHON_BIN": sys.executable},
                )
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn("--two-asset-export", result.stderr)
                self.assertIn("--two-asset-record", result.stderr)
                self.assertFalse(marker.exists())
