"""distribution/models.json against the staged release tarballs, and the models-manifest rules both ports apply."""

from __future__ import annotations

import copy
import json
import unittest
from pathlib import Path

from manifest_tool_tests.models_json_refusal import _refusal

_MODELS_JSON = Path(__file__).resolve().parents[3] / "distribution" / "models.json"
_RELEASES = "https://github.com/codedaptive/mootx01-ee/releases/download/"


def _load(text: str) -> dict:
    return json.loads(text, object_pairs_hook=lambda pairs: {k: v for k, v in reversed(pairs)})


class ModelsJsonTests(unittest.TestCase):
    def setUp(self):
        self.manifest = _load(_MODELS_JSON.read_text())

    def test_entries_pin_the_staged_tarballs(self):
        expected = [
            ("kgf-finders-v2-coreai", "finder", "coreai", True,
             "models-kgf-finders-v2/kgf-finders-v2-apple-be007b70.tar.gz",
             "cc55c349f57ff31a501b0d44df4e5c816bcf2d19b04d520b9f2c0547d0c1124a", 55, 149267105),
            ("kgf-finders-v2-onnx", "finder", "onnx", True, "models-kgf-finders-v2/kgf-finders-v2-onnx-h2.tar.gz",
             "3b1ec06144708b1d7d3dbb3490e65741344bec562df4572a0e11ce175bb814a5", 53, 154775777),
            ("judge-jl-v3-coreai", "judge", "coreai", True, "models-judge-jl-v3/judge-jl-v3-apple-37d81ef2.tar.gz",
             "b22fc56a49ef67c98d73d78831f1726ffc162d25a4abcd7c221366c69e1c31ec", 5, 1076093618),
            ("judge-jl-v3-onnx", "judge", "onnx", True, "models-judge-jl-v3/judge-jl-v3-onnx-c57341a2.tar.gz",
             "bedffae78dea0c22aa39a1613e96ebf54c2918a7a164af785d49a2a51bc3a346", 4, 985803676),
            ("nuextract-tiny-v1.5-coreai", "extractor", "coreai", False,
             "models-nuextract-tiny-v1.5/nuextract-tiny-v1.5-apple.tar.gz",
             "14ff343271c1c565832b76f2c881bfc59ab6dd8ecf36264e660cf7ed7c3bbc87", 4, 683129526),
            ("nuextract-tiny-v1.5-onnx", "extractor", "onnx", False,
             "models-nuextract-tiny-v1.5-onnx/nuextract-tiny-v1.5-onnx.tar.gz",
             "53fa3995b5544f16f94a1781427cea38540241801276f24161d27a543fe85e08", 5, 1983885675),
            ("base-e-v49-coreai", "base", "coreai", True,
             "models-base-e-v49/base-e-v49-coreai.tar.gz",
             "74f5e8369cfe456264ed43d2cb86f0a6685a3d1ee22b7e77935b1bb6353cc86f", 6, 998494258),
            ("base-e-v49-onnx", "base", "onnx", True,
             "models-base-e-v49/base-e-v49-onnx.tar.gz",
             "7ce696e23e0f4a1ddf51a8243d4ae3b6c4e6fd4d7c1fa6fd4332045c86831710", 7, 1984262953),
            ("lora-e-v59-coreai", "adapter", "coreai", True,
             "models-lora-e-v59/lora-e-v59.tar.gz",
             "f683cd40dcbdab44554dbc4cb14fd3936abefbaa0c97aa2bc32a5c12e8065d9b", 2, 17668567),
            ("lora-e-v59-onnx", "adapter", "onnx", True,
             "models-lora-e-v59/lora-e-v59.tar.gz",
             "f683cd40dcbdab44554dbc4cb14fd3936abefbaa0c97aa2bc32a5c12e8065d9b", 2, 17668567),
            ("lora-e-v61-coreai", "adapter", "coreai", True,
             "models-lora-e-v61/lora-e-v61.tar.gz",
             "9c907297d04146135261a1633e7a06b1a04f38a3b163c3d1cef7b7322cfe17a4", 2, 17668591),
            ("lora-e-v61-onnx", "adapter", "onnx", True,
             "models-lora-e-v61/lora-e-v61.tar.gz",
             "9c907297d04146135261a1633e7a06b1a04f38a3b163c3d1cef7b7322cfe17a4", 2, 17668591),
            ("lora-e-v62-coreai", "adapter", "coreai", True,
             "models-lora-e-v62/lora-e-v62.tar.gz",
             "03029a76b873bcffb7eed8eca4266ae54bd3e7b16c0453176bfae105b1ec243a", 2, 17668509),
            ("lora-e-v62-onnx", "adapter", "onnx", True,
             "models-lora-e-v62/lora-e-v62.tar.gz",
             "03029a76b873bcffb7eed8eca4266ae54bd3e7b16c0453176bfae105b1ec243a", 2, 17668509),
            ("lora-e-v65-coreai", "adapter", "coreai", True,
             "models-lora-e-v65/lora-e-v65.tar.gz",
             "7cd6d025385577ac243b066b5198736ef5ddb647c864d55d72043b985ddc5a0a", 2, 17668694),
            ("lora-e-v65-onnx", "adapter", "onnx", True,
             "models-lora-e-v65/lora-e-v65.tar.gz",
             "7cd6d025385577ac243b066b5198736ef5ddb647c864d55d72043b985ddc5a0a", 2, 17668694),
            ("lora-e-v66-coreai", "adapter", "coreai", True,
             "models-lora-e-v66/lora-e-v66.tar.gz",
             "da9b8bd9af40a915eaa6e77843951197ba588e78904ee77d1117b9fa59c75ea5", 2, 17668619),
            ("lora-e-v66-onnx", "adapter", "onnx", True,
             "models-lora-e-v66/lora-e-v66.tar.gz",
             "da9b8bd9af40a915eaa6e77843951197ba588e78904ee77d1117b9fa59c75ea5", 2, 17668619),
            ("lora-e-v71-coreai", "adapter", "coreai", True,
             "models-lora-e-v71/lora-e-v71.tar.gz",
             "b8ba572275a1848704acffa0f12f44ab48be52d09563a5b6a59344711e35be60", 2, 17668476),
            ("lora-e-v71-onnx", "adapter", "onnx", True,
             "models-lora-e-v71/lora-e-v71.tar.gz",
             "b8ba572275a1848704acffa0f12f44ab48be52d09563a5b6a59344711e35be60", 2, 17668476),
            ("lora-e-v72-coreai", "adapter", "coreai", True,
             "models-lora-e-v72/lora-e-v72.tar.gz",
             "de89ded781072c4242698c6501c163c994b56be645078889fa1cb24c1b20af04", 2, 17668480),
            ("lora-e-v72-onnx", "adapter", "onnx", True,
             "models-lora-e-v72/lora-e-v72.tar.gz",
             "de89ded781072c4242698c6501c163c994b56be645078889fa1cb24c1b20af04", 2, 17668480),
        ]
        actual = [(e["id"], e["kind"], e["runtime"], e.get("default"), e["url"], e["sha256"], len(e["files"]),
                   sum(f["bytes"] for f in e["files"])) for e in self.manifest["packages"]]
        self.assertEqual(len(actual), len(expected))
        for want, got in zip(expected, actual):
            with self.subTest(id=want[0]):
                self.assertEqual(got, want[:4] + (_RELEASES + want[4],) + want[5:])

    def test_both_ports_accept_the_file_and_refuse_each_broken_rule(self):
        self.assertIsNone(_refusal(self.manifest))

        def second_default(index, new_id, **changes):
            def duplicate(m):
                entry = m["packages"][index]
                entry["default"] = True
                m["packages"].append({**entry, "id": new_id, **changes})
            return duplicate

        rows = [
            ("repeated id", lambda m: m["packages"][1].update(id="kgf-finders-v2-coreai"),
             "models manifest lists a package id twice"),
            ("second coreai default finder", second_default(0, "kgf-finders-v2-coreai-b"),
             "models manifest names more than one default finder for this port, which takes coreai"),
            ("onnx and candle default extractors", second_default(5, "nuextract-tiny-v1.5-candle", runtime="candle"),
             "models manifest names more than one default extractor for this port, which takes onnx or candle"),
            ("second onnx default base", second_default(7, "base-e-v49-onnx-b"),
             "models manifest names more than one default base for this port, which takes onnx or candle"),
            ("63-hex sha", lambda m: m["packages"][2].update(sha256="8" * 63),
             "models manifest entry judge-jl-v3-coreai: sha256 is not 64 lowercase hex characters"),
            ("bytes as 1.0", lambda m: m["packages"][3]["files"][0].update(bytes=1.0),
             "models manifest entry judge-jl-v3-onnx: files holds an invalid entry"),
            ("bad weights_id", lambda m: m["packages"][4].update(weights_id="numind/NuExtract-tiny-v1.5"),
             "models manifest entry nuextract-tiny-v1.5-coreai: weights_id is not <name>@<sha256>"),
            ("http url", lambda m: m["packages"][0].update(url="http://github.com/x.tar.gz"),
             "models manifest entry kgf-finders-v2-coreai: url is not an https or file URL"),
        ]
        for name, mutate, reason in rows:
            with self.subTest(rule=name):
                mutated = copy.deepcopy(self.manifest)
                mutate(mutated)
                self.assertEqual(_refusal(mutated), reason)
