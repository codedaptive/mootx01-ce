"""Pair verification, planning, packing, recording and CLI tests share two_asset_fixture."""

from __future__ import annotations

import copy
import json
import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

# Isolated Python omits the script folder, so anchor the local module import here.
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import manifest_tools  # noqa: E402
from manifest_tools import (  # noqa: E402
    ExportBarError, ManifestError, _main, check_pack_overlap, directory_sha256, pack_two_asset,
    record_two_asset, sha256_file, verify_manifest_files,
)
from manifest_tool_tests.two_asset_support import (  # noqa: E402
    fake_coreai, passing_export_record, tree_snapshot, two_asset_fixture, write_passing_export_record,
)


class TwoAssetPipelineTests(unittest.TestCase):
    def test_verify_manifest_files(self) -> None:
        for changed in (False, True):
            with self.subTest(changed=changed), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                _, embed, encode, vocab, output = two_asset_fixture(root)
                output.mkdir()
                shutil.copyfile(vocab, output / "vocab.txt")
                shutil.copytree(embed, output / "A-embed.aimodel")
                shutil.copytree(encode, output / "A-encode.aimodel")
                manifest = {
                    "tokenizer_hash": sha256_file(vocab),
                    "files": [
                        {"path": "vocab.txt", "sha256": sha256_file(vocab)},
                        {"path": "A-embed.aimodel", "sha256": directory_sha256(embed), "type": "aimodel_dir"},
                        {"path": "A-encode.aimodel", "sha256": directory_sha256(encode), "type": "aimodel_dir"},
                    ],
                }
                path = root / "manifest.json"
                path.write_text(json.dumps(manifest))
                if changed:
                    (output / "A-encode.aimodel" / "model.bin").write_bytes(b"changed")
                    with self.assertRaises(ManifestError):
                        verify_manifest_files(path, output, "apple")
                else:
                    self.assertEqual(verify_manifest_files(path, output, "apple"), manifest)

    def test_pack_two_asset(self) -> None:
        for case in ("success", "flat", "digest mismatch", "no record", "missing record", "bad record", "both missing",
                     "embed missing", "encode missing", "one asset", "one asset force", "vocab exists", "embed exists",
                     "encode exists", "force", "overlap halves", "overlap vocab", "overlap descendant", "overlap alias", "overlap case variant"):
            with self.subTest(case=case), tempfile.TemporaryDirectory() as tmp, fake_coreai():
                root = Path(tmp)
                prefix, embed, encode, vocab, output = two_asset_fixture(root, flat=case in ("flat", "overlap halves", "overlap alias", "overlap case variant"))
                if case == "overlap case variant" and not (prefix.parent / "a-embed.aimodel").exists():
                    self.skipTest("volume is case-sensitive: a case-variant name is a different file, so there is no alias to refuse")
                if case in ("overlap halves", "overlap case variant"):
                    output = prefix.parent
                elif case == "overlap vocab":
                    output.mkdir()
                    vocab = output / "vocab.txt"
                    vocab.write_bytes(b"source vocab")
                elif case == "overlap descendant":
                    output = embed / "out"
                elif case == "overlap alias":
                    output.symlink_to(prefix.parent, target_is_directory=True)
                record = write_passing_export_record(root, embed, encode)
                if case == "digest mismatch":
                    data = json.loads(record.read_text())
                    data["asset_sha256"]["embed"] = "0" * 64
                    record.write_text(json.dumps(data))
                    output.mkdir()
                    (output / "sentinel").write_bytes(b"untouched")
                elif case == "no record":
                    record = None
                    shutil.rmtree(embed)
                elif case == "missing record":
                    record = root / "absent.json"
                    shutil.rmtree(embed)
                elif case == "bad record":
                    record.write_text(json.dumps({**passing_export_record(), "kind": "encoder"}))
                    shutil.rmtree(embed)
                elif case in ("both missing", "embed missing"):
                    shutil.rmtree(embed)
                    if case == "both missing":
                        shutil.rmtree(encode)
                elif case == "encode missing":
                    shutil.rmtree(encode)
                elif case in ("one asset", "one asset force"):
                    output.mkdir()
                    (output / "A.aimodel").mkdir()
                    (output / "A.aimodel" / "old").write_bytes(b"old")
                elif case in ("vocab exists", "embed exists", "encode exists", "force"):
                    output.mkdir()
                    if case == "vocab exists":
                        (output / "vocab.txt").write_bytes(b"old")
                    else:
                        name = "A-encode.aimodel" if case == "encode exists" else "A-embed.aimodel"
                        (output / name).mkdir()
                        (output / name / "stray").write_bytes(b"old")
                before = tree_snapshot(output)
                if case.startswith("overlap"):
                    sources = (tree_snapshot(embed.parent), tree_snapshot(encode.parent), vocab.read_bytes(), record.read_bytes())
                    try:
                        with self.assertRaises(ManifestError):
                            pack_two_asset(prefix, "a" if case == "overlap case variant" else "A", vocab, output, record, force=True)
                    finally:
                        self.assertEqual((tree_snapshot(embed.parent), tree_snapshot(encode.parent),
                                          vocab.read_bytes() if vocab.exists() else None, record.read_bytes()), sources)
                elif case in ("no record", "missing record", "bad record", "digest mismatch"):
                    with self.assertRaises(ExportBarError):
                        pack_two_asset(prefix, "A", vocab, output, record)
                elif case in ("both missing", "embed missing", "encode missing"):
                    with self.assertRaises(ManifestError) as error:
                        pack_two_asset(prefix, "A", vocab, output, record)
                    self.assertIn(str(encode if case == "encode missing" else embed), str(error.exception))
                elif case in ("one asset", "one asset force", "vocab exists", "embed exists", "encode exists"):
                    with self.assertRaises(ManifestError):
                        pack_two_asset(prefix, "A", vocab, output, record, force=case == "one asset force")
                else:
                    entries = pack_two_asset(prefix, "A", vocab, output, record, force=case == "force")
                    self.assertEqual(entries, [
                        {"path": "vocab.txt", "sha256": sha256_file(vocab)},
                        {"path": "A-embed.aimodel", "sha256": directory_sha256(embed), "type": "aimodel_dir"},
                        {"path": "A-encode.aimodel", "sha256": directory_sha256(encode), "type": "aimodel_dir"},
                    ])
                    self.assertEqual({p.name for p in output.iterdir()}, {"vocab.txt", "A-embed.aimodel", "A-encode.aimodel"})
                    self.assertEqual((output / "vocab.txt").read_bytes(), b"[PAD]\n[UNK]\n")
                    for name, content in (("A-embed.aimodel", b"embed weights"), ("A-encode.aimodel", b"encode weights")):
                        asset = output / name
                        self.assertTrue(asset.is_dir())
                        self.assertEqual({str(p.relative_to(asset)) for p in asset.rglob("*") if p.is_file()}, {"model.bin", "nested/metadata", "functions"})
                        self.assertEqual((asset / "model.bin").read_bytes(), content)
                        self.assertEqual((asset / "nested" / "metadata").read_bytes(), b"metadata")
                    self.assertFalse((output / "A-embed.aimodel" / "stray").exists())
                if case not in ("success", "flat", "force"):
                    self.assertEqual(tree_snapshot(output), before)
                if case == "embed exists":
                    self.assertEqual((output / "A-embed.aimodel" / "stray").read_bytes(), b"old")
                    self.assertFalse((output / "vocab.txt").exists())
                    self.assertFalse((output / "A-encode.aimodel").exists())

    @unittest.skipIf(os.name == "nt" or not hasattr(os, "geteuid") or os.geteuid() == 0,
                     "needs POSIX directory modes and a non-root user to refuse the stat")
    def test_check_pack_overlap_unreadable_target(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp).resolve()
            source = root / "vocab.txt"
            source.write_bytes(b"vocab")
            locked = root / "locked"
            locked.mkdir()
            target = locked / "out"
            target.write_bytes(b"old")
            locked.chmod(0o000)
            try:
                with self.assertRaises(ManifestError) as error:
                    check_pack_overlap([source], [target])
            finally:
                locked.chmod(0o700)
            self.assertIn(f"cannot read {target}", str(error.exception))

    def test_plan_two_asset(self) -> None:
        for case in ("success", "flat", "bad record", "digest mismatch", "missing embed", "missing encode",
                     "wrong embed", "wrong encode", "embed tensors wrong", "encode tensors wrong",
                     "no coreai", "target exists", "force", "one asset"):
            with self.subTest(case=case), tempfile.TemporaryDirectory() as tmp, \
                    (patch.dict(sys.modules, {"coreai.authoring": None}) if case == "no coreai" else fake_coreai()):
                root = Path(tmp)
                prefix, embed, encode, vocab, output = two_asset_fixture(root, flat=case == "flat")
                if case in ("wrong embed", "wrong encode"):
                    target, other = (embed, encode) if case == "wrong embed" else (encode, embed)
                    (target / "functions").write_text((other / "functions").read_text())
                elif case in ("embed tensors wrong", "encode tensors wrong"):
                    half = "embed" if case == "embed tensors wrong" else "encode"
                    path = (embed if half == "embed" else encode) / "functions"
                    functions = json.loads(path.read_text())
                    functions[f"{half}_r1_l32"][0][0][1] = "NDArray (Int16, 1 × 32)"
                    path.write_text(json.dumps(functions))
                record = write_passing_export_record(root, embed, encode)
                if case in ("bad record", "digest mismatch"):
                    data = json.loads(record.read_text())
                    if case == "bad record":
                        data["passed"] = False
                    else:
                        data["asset_sha256"]["embed"] = "0" * 64
                    record.write_text(json.dumps(data))
                elif case in ("missing embed", "missing encode"):
                    shutil.rmtree(embed if case == "missing embed" else encode)
                elif case in ("target exists", "force", "one asset"):
                    output.mkdir()
                    (output / ("A.aimodel" if case == "one asset" else "A-embed.aimodel")).mkdir()
                before = tree_snapshot(output)
                if case in ("success", "flat", "force"):
                    self.assertEqual(manifest_tools.plan_two_asset(prefix, "A", vocab, output, record, force=case == "force"), [
                        {"path": "vocab.txt", "sha256": sha256_file(vocab)},
                        {"path": "A-embed.aimodel", "sha256": directory_sha256(embed), "type": "aimodel_dir"},
                        {"path": "A-encode.aimodel", "sha256": directory_sha256(encode), "type": "aimodel_dir"},
                    ])
                    if case != "force":
                        self.assertFalse(output.exists())
                else:
                    with self.assertRaises(ExportBarError if case in ("bad record", "digest mismatch") else ManifestError):
                        manifest_tools.plan_two_asset(prefix, "A", vocab, output, record)
                self.assertEqual(tree_snapshot(output), before)

    def test_core_ai_two_asset_names_form(self) -> None:
        """Both named model folders sit beside the vocabulary file."""
        with tempfile.TemporaryDirectory() as tmp, fake_coreai():
            root = Path(tmp)
            prefix, embed, encode, vocab, output = two_asset_fixture(root)
            pack_two_asset(prefix, "MsMarcoMinilmL6CrossV1", vocab, output, write_passing_export_record(root, embed, encode))
            self.assertEqual({p.name for p in output.iterdir()}, {
                "vocab.txt", "MsMarcoMinilmL6CrossV1-embed.aimodel", "MsMarcoMinilmL6CrossV1-encode.aimodel",
            })
            self.assertTrue((output / "MsMarcoMinilmL6CrossV1-embed.aimodel").is_dir())
            self.assertTrue((output / "MsMarcoMinilmL6CrossV1-encode.aimodel").is_dir())
            self.assertTrue((output / "vocab.txt").is_file())

    def test_record_two_asset(self) -> None:
        for case in ("success", "no versions", "tokenizer mismatch", "bad record", "digest mismatch"):
            with self.subTest(case=case), tempfile.TemporaryDirectory() as tmp, fake_coreai():
                root = Path(tmp)
                prefix, embed, encode, vocab, output = two_asset_fixture(root)
                record = write_passing_export_record(root, embed, encode)
                entries = pack_two_asset(prefix, "A", vocab, output, record)
                manifest = {
                    "tokenizer_hash": "0" * 64 if case == "tokenizer mismatch" else sha256_file(vocab),
                    "ext": {"source": "fixture", "coreai_export": {
                        "dtype": "float16", "shapes": ["r1_l32"], "output": "logits",
                        "coreai_torch": "0.4.2", "coreai_core": "9.9.9"}},
                    "model_id": "fixture",
                    "files": [
                        {"path": "vocab.txt", "sha256": sha256_file(vocab)},
                        {"path": "Old.aimodel", "sha256": "1" * 64, "type": "aimodel_dir"},
                    ],
                }
                path = root / "manifest.json"
                path.write_text(json.dumps(manifest, indent=2))
                before = path.read_bytes()
                if case == "bad record":
                    record.write_text(json.dumps({**passing_export_record(), "kind": "encoder"}))
                elif case in ("no versions", "digest mismatch"):
                    data = json.loads(record.read_text())
                    if case == "no versions":
                        del data["coreai_torch"], data["coreai_core"]
                    else:
                        data["asset_sha256"]["embed"] = "0" * 64
                    record.write_text(json.dumps(data))
                if case not in ("success", "no versions"):
                    with self.assertRaises(ManifestError if case == "tokenizer mismatch" else ExportBarError):
                        record_two_asset(path, entries, record)
                    self.assertEqual(path.read_bytes(), before)
                else:
                    result = record_two_asset(path, entries, record)
                    block = {"dtype": "float16", "shapes": list(manifest_tools.SHAPE_LADDER), "output": "logits", "max_abs_diff": 0.006}
                    if case == "success":
                        block.update({"coreai_torch": "0.4.3", "coreai_core": "1.0.0b3"})
                    expected = {**manifest, "files": entries, "ext": {"source": "fixture", "coreai_export": block}}
                    self.assertEqual(result, expected)
                    self.assertEqual(json.loads(path.read_text()), expected)

    def test_pack_two_asset_cli(self) -> None:
        for case in ("with manifest", "without manifest", "tokenizer mismatch", "no record", "bad record", "missing encode",
                     "absent manifest", "extra file", "wrong functions"):
            with self.subTest(case=case), tempfile.TemporaryDirectory() as tmp, fake_coreai():
                root = Path(tmp)
                prefix, embed, encode, vocab, output = two_asset_fixture(root)
                if case == "wrong functions":
                    (embed / "functions").write_text((encode / "functions").read_text())
                record = write_passing_export_record(root, embed, encode)
                path = root / "manifest.json"
                if case in ("with manifest", "tokenizer mismatch", "extra file"):
                    path.write_text(json.dumps({
                        "tokenizer_hash": "0" * 64 if case == "tokenizer mismatch" else sha256_file(vocab), "ext": {"source": "fixture"},
                        "files": [
                            {"path": "vocab.txt", "sha256": sha256_file(vocab)},
                            {"path": "Old.aimodel", "sha256": "1" * 64, "type": "aimodel_dir"},
                        ],
                    }))
                    if case == "extra file":
                        manifest = json.loads(path.read_text())
                        manifest["files"].append({"path": "extra.bin", "sha256": "2" * 64})
                        path.write_text(json.dumps(manifest))
                elif case == "bad record":
                    record.write_text(json.dumps({**passing_export_record(), "kind": "encoder"}))
                elif case == "missing encode":
                    shutil.rmtree(encode)
                args = ["pack-two-asset", "--export", str(prefix), "--artifact-name", "A",
                        "--vocab", str(vocab), "--output-dir", str(output)]
                if case != "no record":
                    args += ["--export-record", str(record)]
                if case in ("with manifest", "tokenizer mismatch", "absent manifest", "extra file"):
                    args += ["--manifest", str(path)]
                self.assertEqual(_main(args), {"no record": 3, "bad record": 3, "missing encode": 1,
                                               "tokenizer mismatch": 1, "absent manifest": 1,
                                               "extra file": 1, "wrong functions": 1}.get(case, 0))
                if case in ("with manifest", "without manifest"):
                    self.assertEqual({p.name for p in output.iterdir()}, {"vocab.txt", "A-embed.aimodel", "A-encode.aimodel"})
                    if case == "with manifest":
                        verified = verify_manifest_files(path, output, "apple")
                        self.assertEqual([entry["path"] for entry in verified["files"]],
                                         ["vocab.txt", "A-embed.aimodel", "A-encode.aimodel"])
                        self.assertEqual(verified["ext"]["coreai_export"], {
                            "dtype": "float16", "shapes": list(manifest_tools.SHAPE_LADDER), "output": "logits",
                            "max_abs_diff": 0.006, "coreai_torch": "0.4.3", "coreai_core": "1.0.0b3"})
                    else:
                        self.assertFalse(path.exists())
                else:
                    self.assertFalse(output.exists())
