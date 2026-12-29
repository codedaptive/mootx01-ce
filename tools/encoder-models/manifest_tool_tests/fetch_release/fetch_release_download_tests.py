"""Release downloads through the fetch command with offline HTTP stand-ins."""

import json
import tempfile
import unittest
from pathlib import Path

from manifest_tool_tests.fetch_release.fetch_standins import ASSET_SHA, LOCATION, REPO, TOKEN, fetch_fixture


class FetchReleaseDownloadTests(unittest.TestCase):
    def test_gh_download(self):
        for token in (True, False):
            with self.subTest(token=token), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                tag, asset, result, requests = fetch_fixture(root, "gh", token, "found")
                argv = json.loads((root / "gh-argv.json").read_text())
                self.assertEqual(argv[:8], ["release", "download", tag, "-R", REPO, "-p", asset, "-O"])
                self.assertEqual(len(argv), 9)
                self.assertTrue(argv[8].endswith("/" + asset))
                self.assertEqual(requests, [])
                self.assertEqual(result.returncode, 1)
                self.assertIn("tarball sha256 mismatch", result.stderr)
                self.assertIn(f"actual:   {ASSET_SHA}", result.stderr)

    def test_authenticated_download(self):
        for tool in ("curl", "wget"):
            with self.subTest(tool=tool), tempfile.TemporaryDirectory() as directory:
                tag, asset, result, requests = fetch_fixture(Path(directory), tool, True, "found")
                api = f"https://api.github.com/repos/{REPO}/releases"
                self.assertEqual([r["url"] for r in requests],
                                 [f"{api}/tags/{tag}", f"{api}/assets/456", LOCATION])
                self.assertEqual(requests[0]["headers"], {
                    "authorization": f"token {TOKEN}", "accept": "application/vnd.github+json"})
                self.assertEqual(requests[1]["headers"], {
                    "authorization": f"token {TOKEN}", "accept": "application/octet-stream"})
                self.assertNotIn("authorization", requests[2]["headers"])
                self.assertEqual([requests[0]["mode"], requests[1]["mode"]], [0o600, 0o600])
                for request in requests:
                    self.assertNotIn(TOKEN, " ".join(request["argv"]))
                self.assertNotIn(TOKEN, result.stdout + result.stderr)
                self.assertEqual(result.returncode, 1)
                self.assertIn("tarball sha256 mismatch", result.stderr)
                self.assertIn(f"actual:   {ASSET_SHA}", result.stderr)

    def test_authenticated_download_failure(self):
        for tool in ("curl", "wget"):
            for release in ("absent", "404", "redirect"):
                with self.subTest(tool=tool, release=release), tempfile.TemporaryDirectory() as directory:
                    tag, asset, result, requests = fetch_fixture(Path(directory), tool, True, release)
                    self.assertEqual(result.returncode, 1)
                    self.assertIn(f"release tag {tag} (asset {asset}) not found in {REPO}", result.stderr)
                    self.assertNotIn("unauthorized or missing", result.stderr)
                    self.assertEqual([r["url"] for r in requests],
                                     [f"https://api.github.com/repos/{REPO}/releases/tags/{tag}"])
                    self.assertNotIn(TOKEN, result.stdout + result.stderr)
                    for request in requests:
                        self.assertNotIn(TOKEN, " ".join(request["argv"]))

    def test_unauthenticated_download_failure(self):
        for tool in ("curl", "wget"):
            for status in (401, 404):
                with self.subTest(tool=tool, status=status), tempfile.TemporaryDirectory() as directory:
                    tag, asset, result, requests = fetch_fixture(Path(directory), tool, False, f"browser-{status}")
                    self.assertEqual(result.returncode, 1)
                    self.assertEqual(result.stderr.strip().splitlines()[-1],
                                     f"fetch-release: release tag {tag} (asset {asset}) unauthorized or missing in {REPO}"
                                     " (private repo? log in with gh or set GH_TOKEN); no other repository is tried")
                    self.assertNotIn("not found in", result.stderr)
                    self.assertEqual([r["url"] for r in requests],
                                     [f"https://github.com/{REPO}/releases/download/{tag}/{asset}"])
                    self.assertNotIn("authorization", requests[0]["headers"])

    def test_gh_logged_out_download_failure(self):
        rows = [("curl", 401, "out"), ("curl", 404, "out"), ("wget", 401, "out"), ("wget", 404, "out"),
                ("curl", 401, "failing"), ("wget", 404, "empty")]
        for tool, status, gh in rows:
            with self.subTest(tool=tool, status=status, gh=gh), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                tag, asset, result, requests = fetch_fixture(root, tool, False, f"browser-{status}", gh=gh)
                self.assertEqual(result.returncode, 1)
                self.assertEqual(result.stderr.strip().splitlines()[-1],
                                 f"fetch-release: release tag {tag} (asset {asset}) unauthorized or missing in {REPO}"
                                 " (private repo? log in with gh or set GH_TOKEN); no other repository is tried")
                self.assertNotIn("not found in", result.stderr)
                self.assertEqual([r["url"] for r in requests],
                                 [f"https://github.com/{REPO}/releases/download/{tag}/{asset}"])
                self.assertNotIn("authorization", requests[0]["headers"])
                self.assertFalse((root / "gh-argv.json").exists())

    def test_unauthenticated_download(self):
        for tool in ("curl", "wget"):
            with self.subTest(tool=tool), tempfile.TemporaryDirectory() as directory:
                tag, asset, result, requests = fetch_fixture(Path(directory), tool, False, "found")
                self.assertEqual([r["url"] for r in requests],
                                 [f"https://github.com/{REPO}/releases/download/{tag}/{asset}"])
                self.assertNotIn("authorization", requests[0]["headers"])
                self.assertEqual(result.returncode, 1)
                self.assertIn("tarball sha256 mismatch", result.stderr)
                self.assertIn(f"actual:   {ASSET_SHA}", result.stderr)
