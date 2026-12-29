"""Release asset lookup through the manifest interface."""

import io
import json
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

import manifest_tools


class ReleaseAssetIdTests(unittest.TestCase):
    def test_release_asset_id(self):
        rows = (
            ("exact match", {"assets": [{"name": "model.tar.gz.extra", "id": 12},
                                       {"name": "model.tar.gz", "id": 456},
                                       {"name": "other", "id": 789}]}, "model.tar.gz", 456),
            ("prefix only", {"assets": [{"name": "model.tar.gz.extra", "id": 12}]}, "model.tar.gz", None),
            ("absent", {"assets": [{"name": "other", "id": 789}]}, "model.tar.gz", None),
            ("no assets", {}, "model.tar.gz", None),
            ("non-object", [], "model.tar.gz", None),
        )
        for label, release, name, expected in rows:
            with self.subTest(label):
                if expected is None:
                    with self.assertRaises(manifest_tools.ManifestError):
                        manifest_tools.release_asset_id(release, name)
                else:
                    self.assertEqual(manifest_tools.release_asset_id(release, name), expected)

    def test_release_asset_id_cli(self):
        for name, expected_rc, expected_text in (("model.tar.gz", 0, "456\n"),
                                                  ("missing.tar.gz", 1, "missing.tar.gz")):
            with self.subTest(name), tempfile.TemporaryDirectory() as directory:
                release = Path(directory) / "release.json"
                release.write_text(json.dumps({"assets": [{"name": "model.tar.gz.extra", "id": 12},
                                                           {"name": "model.tar.gz", "id": 456}]}))
                out, err = io.StringIO(), io.StringIO()
                with redirect_stdout(out), redirect_stderr(err):
                    rc = manifest_tools._main(["release-asset-id", "--release", str(release), "--name", name])
                self.assertEqual(rc, expected_rc)
                if rc == 0:
                    self.assertEqual(out.getvalue(), expected_text)
                else:
                    self.assertIn("manifest error:", err.getvalue())
                    self.assertIn(expected_text, err.getvalue())
