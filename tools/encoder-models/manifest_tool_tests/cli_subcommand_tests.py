"""The verify-cross, check-apple-vocab, pack-onnx and pack-files CLI subcommands, through _main, and the import-onnx-source.py script."""

from __future__ import annotations

import hashlib
import io
import json
import sys
import tarfile
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from manifest_tools import _main  # noqa: E402
from manifest_tool_tests.manifest_record_support import cross_manifest_record, onnx_files, onnx_pack_tree  # noqa: E402
from manifest_tool_tests.onnx_source_support import onnx_import_inputs, run_import_onnx_source  # noqa: E402


_CROSS_ARGS = [
    "--hf-repo", "owner/cross",
    "--revision", "b" * 40,
    "--max-sequence", "8",
    "--pool", "5",
    "--head", "3",
    "--spans", "2",
    "--rrf-k", "60",
]


def _run(argv: list[str]) -> tuple[int, str, str]:
    out, err = io.StringIO(), io.StringIO()
    with redirect_stdout(out), redirect_stderr(err):
        rc = _main(argv)
    return rc, out.getvalue(), err.getvalue()


class VerifyCrossSubcommandTests(unittest.TestCase):
    """Tests for the `verify-cross` CLI subcommand."""

    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory(prefix="verify-cross-tests-")
        self.root = Path(self.temporary.name)
        self.manifest = self.root / "cross.json"
        record = cross_manifest_record(self.root, onnx_files(self.root))
        self.manifest.write_text(json.dumps(record))

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def _verify(self, platform: str, model_id: str = "fixture-cross-v1") -> tuple[int, str, str]:
        return _run([
            "verify-cross",
            "--manifest", str(self.manifest),
            "--root", str(self.root),
            "--platform", platform,
            "--model-id", model_id,
            *_CROSS_ARGS,
        ])

    def test_valid_onnx_cross_manifest_exits_zero(self) -> None:
        rc, _, err = self._verify("onnx")
        self.assertEqual(rc, 0, err)

    def test_wrong_model_id_is_rejected(self) -> None:
        rc, _, err = self._verify("onnx", model_id="other-model")
        self.assertEqual(rc, 1)
        self.assertIn("model_id mismatch", err)

    def test_wrong_digest_is_rejected(self) -> None:
        (self.root / "CrossFixture" / "weights.bin").write_bytes(b"changed weights")
        rc, _, err = self._verify("onnx")
        self.assertEqual(rc, 1)
        self.assertIn("CrossFixture: sha256 mismatch", err)

    def test_linux_platform_is_refused(self) -> None:
        with self.assertRaises(SystemExit):
            self._verify("linux")


class CheckAppleVocabSubcommandTests(unittest.TestCase):
    def test_vocab_against_tokenizer_hash(self) -> None:
        vocab_bytes = b"[PAD]\n[UNK]\n[CLS]\n[SEP]\n"
        vocab_hash = hashlib.sha256(vocab_bytes).hexdigest()
        other_hash = hashlib.sha256(b"[PAD]\n[UNK]\n").hexdigest()
        rows = [
            ("matching vocab", vocab_hash, 0, f"tokenizer_hash {vocab_hash}"),
            ("mismatched vocab", other_hash, 1, f"{vocab_hash} does not equal"),
            ("uppercase tokenizer_hash", vocab_hash.upper(), 1, "64 lowercase hex"),
            ("prefixed tokenizer_hash", f"sha256:{vocab_hash}", 1, "64 lowercase hex"),
        ]
        for label, tokenizer_hash, expected_rc, token in rows:
            with self.subTest(label), tempfile.TemporaryDirectory(prefix="apple-vocab-tests-") as name:
                root = Path(name)
                vocab = root / "vocab.txt"
                vocab.write_bytes(vocab_bytes)
                manifest = root / "apple.json"
                manifest.write_text(json.dumps({"tokenizer_hash": tokenizer_hash}))
                rc, out, err = _run(["check-apple-vocab", "--manifest", str(manifest), "--vocab", str(vocab)])
                self.assertEqual(rc, expected_rc, err)
                self.assertIn(token, out + err)


class PackOnnxSubcommandTests(unittest.TestCase):
    def test_pack_onnx_cli(self) -> None:
        with tempfile.TemporaryDirectory(prefix="pack-onnx-cli-tests-") as name:
            root = Path(name)
            onnx_pack_tree(root / "tree")
            tarball = root / "out.tar.gz"
            argv = ["pack-onnx", "--root", str(root / "tree"), "--artifact", "Art", "--tarball", str(tarball)]
            for label, expected_rc in (("packs", 0), ("refuses the existing tarball", 1)):
                with self.subTest(label):
                    rc, out, err = _run(argv)
                    self.assertEqual(rc, expected_rc, err)
                    if expected_rc == 0:
                        digest = hashlib.sha256(tarball.read_bytes()).hexdigest()
                        self.assertEqual(out, f"packed {tarball} sha256 {digest}\n")
                    else:
                        self.assertIn("manifest error: tarball already exists", err)


    def test_pack_files_cli(self) -> None:
        with tempfile.TemporaryDirectory(prefix="pack-files-cli-tests-") as name:
            root = Path(name)
            (root / "b.onnx").write_bytes(b"model")
            (root / "a.json").write_bytes(b"{}")
            tarball = root / "out.tar.gz"
            rc, out, err = _run(["pack-files", "--tarball", str(tarball), "--top", "pkg", str(root / "b.onnx"), str(root / "a.json")])
            self.assertEqual(rc, 0, err)
            digest = hashlib.sha256(tarball.read_bytes()).hexdigest()
            self.assertEqual(out, f"packed {tarball} sha256 {digest}\n")
            with tarfile.open(tarball) as tar:
                self.assertEqual(tar.getnames(), ["pkg", "pkg/a.json", "pkg/b.onnx"])

class ImportOnnxSourceScriptTests(unittest.TestCase):
    def test_import_onnx_source_script(self) -> None:
        """The graph pin detects skipped or incorrect initializer location rewrites."""
        graph_bytes = b'[["weight", 1, [["location", "Art.weights"], ["offset", "0"]]]]'
        stub_sha = "22000bf8a55591b3b1dfa61fcce1b9943b6512e6b380e9a48bff72f63b7e7405"
        rows = [("wrong graph pin", "0" * 64, 1), ("matching graph pin", stub_sha, 0)]
        for label, pin, expected_rc in rows:
            with self.subTest(label), tempfile.TemporaryDirectory(prefix="import-onnx-source-tests-") as name:
                output = Path(name) / "out"
                rc, out, err = run_import_onnx_source(onnx_import_inputs(Path(name), pin))
                self.assertEqual(rc, expected_rc, err)
                if expected_rc == 1:
                    self.assertIn(f"manifest error: Art-r1_l256.onnx: sha256 mismatch; expected {'0' * 64}, got {stub_sha}", err)
                    self.assertEqual(list(output.iterdir()), [])
                    continue
                self.assertEqual((output / "Art" / "Art-r1_l256.onnx").read_bytes(), graph_bytes)
                self.assertIn(f"sha256 {stub_sha}", out)
