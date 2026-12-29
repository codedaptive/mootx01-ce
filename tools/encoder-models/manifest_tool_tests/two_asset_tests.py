"""Unit tests for two-asset names, shapes, signatures, manifest build, coverage and export bar."""

from __future__ import annotations

import copy
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

# Isolated Python omits the script folder, so anchor the local module import here.
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import manifest_tools  # noqa: E402
from manifest_tools import (  # noqa: E402
    ExportBarError, ManifestError, check_export_bar, two_asset_artifact,
    two_asset_names, validate_coverage,
)
from manifest_tool_tests.two_asset_support import fake_coreai, fixture_functions, passing_export_record  # noqa: E402


class TwoAssetTests(unittest.TestCase):
    def test_shape_constants(self) -> None:
        self.assertEqual(manifest_tools.SHAPE_LADDER,
                         ("r1_l32", "r1_l64", "r16_l128", "r64_l128", "r16_l256", "r1_l512"))
        self.assertEqual(manifest_tools.EMBED_FUNCTION_PREFIX, "embed_")
        self.assertEqual(manifest_tools.ENCODE_FUNCTION_PREFIX, "encode_")

    def test_check_function_names(self) -> None:
        embed = [f"embed_{shape}" for shape in manifest_tools.SHAPE_LADDER]
        encode = [f"encode_{shape}" for shape in manifest_tools.SHAPE_LADDER]
        for case, embeds, encodes, bad_asset in (
            ("shuffled", embed[::-1], encode[::-1], None),
            ("embed missing", embed[:-1], encode, "embed"),
            ("encode missing", embed, encode[1:], "encode"),
            ("encode has embed", embed, embed, "encode"),
            ("embed extra", embed + ["main"], encode, "embed"),
            ("embed bare", list(manifest_tools.SHAPE_LADDER), encode, "embed"),
            ("swapped", encode, embed, "embed"),
        ):
            with self.subTest(case=case):
                if bad_asset:
                    with self.assertRaisesRegex(ManifestError, bad_asset):
                        manifest_tools.check_function_names(embeds, encodes)
                else:
                    self.assertIsNone(manifest_tools.check_function_names(embeds, encodes))

    def test_shape_size(self) -> None:
        for shape, expected in (("r1_l32", (1, 32)), ("r1_l64", (1, 64)), ("r16_l128", (16, 128)),
                                ("r64_l128", (64, 128)), ("r16_l256", (16, 256)), ("r1_l512", (1, 512)),
                                ("r0_l32", None), ("r1_l0", None), ("16x128", None),
                                ("r16_l", None), ("embed_r1_l32", None)):
            with self.subTest(shape=shape):
                if expected is None:
                    with self.assertRaises(ManifestError):
                        manifest_tools.shape_size(shape)
                else:
                    self.assertEqual(manifest_tools.shape_size(shape), expected)

    def test_asset_functions(self) -> None:
        expected = {
            "embed_r1_l64": ([('input_lo', 'NDArray (Float16, 1 × 64)'), ('input_hi', 'NDArray (Float16, 1 × 64)')],
                             [('embeddings', 'NDArray (Float16, 1 × 384 × 1 × 64)')]),
            "encode_r1_l32": ([('embeddings', 'NDArray (Float16, 1 × 384 × 1 × 32)')],
                              [('logits', 'NDArray (Float16, 1)')]),
        }
        for case in ("names", "no summary", "no coreai"):
            with self.subTest(case=case), tempfile.TemporaryDirectory() as tmp:
                asset = Path(tmp)
                if case == "names":
                    (asset / "functions").write_text(json.dumps(expected))
                if case == "no coreai":
                    with patch.dict(sys.modules, {"coreai.authoring": None}), self.assertRaisesRegex(ManifestError, "COREAI_PYTHON"):
                        manifest_tools.asset_functions(asset)
                else:
                    with fake_coreai():
                        if case == "names":
                            self.assertEqual(manifest_tools.asset_functions(asset), expected)
                            self.assertEqual(list(manifest_tools.asset_functions(asset)), ["embed_r1_l64", "encode_r1_l32"])
                        else:
                            with self.assertRaises(ManifestError):
                                manifest_tools.asset_functions(asset)

    def test_check_function_signatures(self) -> None:
        real_embed = ([('input_hi', 'NDArray (Float16, 16 × 128)'), ('input_lo', 'NDArray (Float16, 16 × 128)'),
                       ('token_type_ids', 'NDArray (Float16, 16 × 128)')],
                      [('embeddings', 'NDArray (Float16, 16 × 384 × 1 × 128)')])
        real_encode = ([('embeddings', 'NDArray (Float16, 16 × 384 × 1 × 128)'),
                        ('attention_mask', 'NDArray (Float16, 16 × 128)')], [('logits', 'NDArray (Float16, 16)')])
        for case, bad in (("correct", None), ("real pair", None), ("reordered", None),
                          ("int16", "embed_r1_l32"), ("swapped dimensions", "embed_r16_l128"),
                          ("extra input", "embed_r1_l32"), ("missing input", "embed_r1_l32"),
                          ("duplicate input", "embed_r1_l32"), ("width", "embed_r1_l32"),
                          ("logits rank", "encode_r1_l32"), ("second output", "encode_r1_l32"),
                          ("encode tensor", "encode_r1_l32")):
            with self.subTest(case=case):
                embed, encode = fixture_functions("embed"), fixture_functions("encode")
                if case == "real pair":
                    embed["embed_r16_l128"], encode["encode_r16_l128"] = real_embed, real_encode
                elif case == "reordered":
                    embed["embed_r1_l32"][0].reverse()
                    encode["encode_r1_l32"][0].reverse()
                elif case == "int16":
                    embed[bad][0][0] = ("input_hi", "NDArray (Int16, 1 × 32)")
                elif case == "swapped dimensions":
                    embed[bad][0][0] = ("input_hi", "NDArray (Float16, 128 × 16)")
                elif case == "extra input":
                    embed[bad][0].append(("extra", "NDArray (Float16, 1 × 32)"))
                elif case == "missing input":
                    embed[bad][0].pop()
                elif case == "duplicate input":
                    embed[bad][0].append(embed[bad][0][0])
                elif case == "width":
                    embed[bad][1][0] = ("embeddings", "NDArray (Float16, 1 × 383 × 1 × 32)")
                elif case == "logits rank":
                    encode[bad][1][0] = ("logits", "NDArray (Float16, 1 × 1)")
                elif case == "second output":
                    encode[bad][1].append(("extra", "NDArray (Float16, 1)"))
                elif case == "encode tensor":
                    encode[bad][0][1] = ("attention_mask", "NDArray (Int16, 1 × 32)")
                if bad:
                    with self.assertRaisesRegex(ManifestError, bad):
                        manifest_tools.check_function_signatures(embed, encode)
                else:
                    self.assertIsNone(manifest_tools.check_function_signatures(embed, encode))

    def test_two_asset_manifest(self) -> None:
        entries = [
            {"path": "vocab.txt", "sha256": "a" * 64},
            {"path": "A-embed.aimodel", "sha256": "b" * 64, "type": "aimodel_dir"},
            {"path": "A-encode.aimodel", "sha256": "c" * 64, "type": "aimodel_dir"},
        ]
        for case in ("success", "tokenizer mismatch", "digest mismatch", "extra file"):
            with self.subTest(case=case):
                manifest = {"tokenizer_hash": "a" * 64, "model_id": "fixture",
                            "ext": {"source": "fixture", "directory_hash_algorithm": "sorted-tree-v1",
                                    "artifacts": {"mlpackage": {"sha256": "f" * 64}},
                                    "tools": {"coremltools": "8.0", "xcode": "16.0"},
                                    "converter_script_sha256": "9" * 64},
                            "files":[{"path": "vocab.txt", "sha256": "a" * 64},
                                      {"path": "Old.aimodel", "sha256": "d" * 64, "type": "aimodel_dir"}]}
                record = passing_export_record()
                record["asset_sha256"] = {"embed": "b" * 64, "encode": "c" * 64}
                if case == "tokenizer mismatch":
                    manifest["tokenizer_hash"] = "0" * 64
                elif case == "digest mismatch":
                    record["asset_sha256"]["embed"] = "0" * 64
                elif case == "extra file":
                    manifest["files"].append({"path": "extra.bin", "sha256": "e" * 64})
                before = copy.deepcopy(manifest)
                if case == "success":
                    expected = {**manifest, "files": entries, "ext": {
                        "source": "fixture", "directory_hash_algorithm": "sorted-tree-v1", "coreai_export": {
                        "dtype": "float16", "shapes": list(manifest_tools.SHAPE_LADDER), "output": "logits",
                        "max_abs_diff": 0.006, "coreai_torch": "0.4.3", "coreai_core": "1.0.0b3"}}}
                    self.assertEqual(manifest_tools.two_asset_manifest(manifest, entries, record), expected)
                else:
                    with self.assertRaises(ExportBarError if case == "digest mismatch" else ManifestError):
                        manifest_tools.two_asset_manifest(manifest, entries, record)
                self.assertEqual(manifest, before)

    def test_two_asset_names(self) -> None:
        for artifact, expected in (
            ("MsMarcoMinilmL6CrossV1", ("MsMarcoMinilmL6CrossV1-embed.aimodel", "MsMarcoMinilmL6CrossV1-encode.aimodel")),
            ("A", ("A-embed.aimodel", "A-encode.aimodel")),
            ("", None),
        ):
            with self.subTest(artifact=artifact):
                if expected is None:
                    with self.assertRaises(ManifestError):
                        two_asset_names(artifact)
                else:
                    self.assertEqual(two_asset_names(artifact), expected)

    def test_two_asset_artifact(self) -> None:
        for paths, expected in (
            ({"A-embed.aimodel", "A-encode.aimodel"}, "A"),
            ({"MsMarcoMinilmL6CrossV1-encode.aimodel", "MsMarcoMinilmL6CrossV1-embed.aimodel"}, "MsMarcoMinilmL6CrossV1"),
            ({"A-embed.aimodel"}, None),
            ({"A-embed.aimodel", "B-encode.aimodel"}, None),
            ({"-embed.aimodel", "-encode.aimodel"}, None),
            ({"A-embed.aimodel", "A-encode.aimodel", "A.aimodel"}, None),
            ({"X.aimodel", "Y.aimodel"}, None),
        ):
            with self.subTest(paths=paths):
                self.assertEqual(two_asset_artifact(iter(paths)), expected)

    def test_validate_coverage(self) -> None:
        vocab = {"path": "vocab.txt", "sha256": "0" * 64}
        model = lambda path: {"path": path, "sha256": "1" * 64, "type": "aimodel_dir"}
        embed, encode = model("A-embed.aimodel"), model("A-encode.aimodel")
        for name, entries, accepted in (
            ("single", [vocab, model("MsMarcoMinilmL6CrossV1.aimodel")], True),
            ("pair", [vocab, embed, encode], True),
            ("pair reversed", [vocab, encode, embed], True),
            ("embed only", [vocab, embed], False),
            ("encode only", [vocab, encode], False),
            ("mismatched", [vocab, embed, model("B-encode.aimodel")], False),
            ("three", [vocab, embed, encode, model("A.aimodel")], False),
            ("not a pair", [vocab, model("X.aimodel"), model("Y.aimodel")], False),
            ("empty prefix", [vocab, model("-embed.aimodel"), model("-encode.aimodel")], False),
            ("no vocab", [embed, encode], False),
            ("extra file", [vocab, embed, encode, {"path": "extra.bin", "sha256": "2" * 64}], False),
        ):
            with self.subTest(case=name):
                if accepted:
                    self.assertEqual(validate_coverage({"files": entries}, "apple"), entries)
                else:
                    with self.assertRaises(ManifestError):
                        validate_coverage({"files": entries}, "apple")

    def test_check_export_bar(self) -> None:
        shapes = list(manifest_tools.SHAPE_LADDER)
        expected = {"dtype": "float16", "shapes": shapes, "output": "logits", "max_abs_diff": 0.006,
                    "coreai_torch": "0.4.3", "coreai_core": "1.0.0b3"}
        cases = ("mapping", "string", "no versions", "recorded diff", "reordered", "matching digests",
                 "float32", "five shapes", "prefixed", "seventh", "duplicate", "first failed", "last failed",
                 "first missing", "last missing", "passed false", "passed missing", "diff missing", "encoder",
                 "multiple outputs", "digests missing", "embed differs", "encode differs",
                 "failing duplicate", "passing duplicate", "extra failing entry", "extra passing entry")
        for case in cases:
            with self.subTest(case=case):
                record = copy.deepcopy(passing_export_record())
                want = copy.deepcopy(expected)
                digests = None
                if case == "string":
                    record["output"] = "logits"
                elif case == "no versions":
                    for key in ("coreai_torch", "coreai_core"):
                        del record[key], want[key]
                elif case == "recorded diff":
                    record["max_abs_diff"] = want["max_abs_diff"] = 0.5
                elif case == "reordered":
                    record["entrypoints"].reverse()
                    want["shapes"].reverse()
                elif case in ("matching digests", "digests missing", "embed differs", "encode differs"):
                    digests = ("a" * 64, "b" * 64)
                    if case != "digests missing":
                        record["asset_sha256"] = {"embed": digests[0], "encode": digests[1]}
                    if case == "embed differs":
                        record["asset_sha256"]["embed"] = "c" * 64
                    elif case == "encode differs":
                        record["asset_sha256"]["encode"] = "c" * 64
                elif case == "float32":
                    record["dtype"] = "float32"
                elif case == "five shapes":
                    record["entrypoints"].pop()
                    record["checks"].pop()
                elif case == "prefixed":
                    record["entrypoints"][0] = record["checks"][0]["entrypoint"] = "embed_r1_l32"
                elif case == "seventh":
                    record["entrypoints"].append("r2_l32")
                    record["checks"].append({**record["checks"][0], "entrypoint": "r2_l32"})
                elif case == "duplicate":
                    record["entrypoints"].append("r1_l32")
                    record["checks"].append(copy.deepcopy(record["checks"][0]))
                elif case in ("failing duplicate", "passing duplicate", "extra failing entry", "extra passing entry"):
                    extra = copy.deepcopy(record["checks"][0])
                    extra["passed"] = case in ("passing duplicate", "extra passing entry")
                    if case.startswith("extra"):
                        extra["entrypoint"] = "r2_l32"
                    record["checks"].insert(0, extra)
                elif case in ("first failed", "last failed"):
                    record["checks"][0 if case == "first failed" else 5]["passed"] = False
                elif case in ("first missing", "last missing"):
                    record["checks"].pop(0 if case == "first missing" else 5)
                elif case == "passed false":
                    record["passed"] = False
                elif case == "passed missing":
                    del record["passed"]
                elif case == "diff missing":
                    del record["max_abs_diff"]
                elif case == "encoder":
                    record["kind"] = "encoder"
                elif case == "multiple outputs":
                    record["output"] = {"logits": [], "pooled": []}
                if case in ("mapping", "string", "no versions", "recorded diff", "reordered", "matching digests"):
                    self.assertEqual(check_export_bar(record, digests) if digests else check_export_bar(record), want)
                else:
                    with self.assertRaises(ExportBarError):
                        check_export_bar(record, digests) if digests else check_export_bar(record)
