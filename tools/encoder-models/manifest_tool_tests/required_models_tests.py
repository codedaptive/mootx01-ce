"""The installers' model pins against distribution/required-models.tsv, and the block lint."""

from __future__ import annotations

import json
import sys
import unittest
from pathlib import Path


class InstallerPinParityTests(unittest.TestCase):
    """The installers' model pins come from one list,
    distribution/required-models.tsv, and that list's pins equal the conversion
    manifests. A model bump that updates a manifest but not the list (or a
    digest table kept by hand inside an installer script) is caught here.
    `required_models.py check` (make check-required-models) runs the same
    comparison over every row; these tests keep it inside this suite.
    """

    _REPO_ROOT = Path(__file__).parent.parent.parent.parent
    _TOOLS = _REPO_ROOT / "tools" / "encoder-models"
    _INSTALLERS = [_REPO_ROOT / "install.ps1", _REPO_ROOT / "scripts" / "install.ps1"]
    _LINUX_ROWS = [
        ("arctic-embed-s-w60", "encoder-models-arctic-v2-onnx.json", "arctic-embed-s-w60-onnx-31e0ca8f.tar.gz",
         {"vocab.txt": False, "ArcticEmbedS": True}),
        ("gliclass-instruct-edge-v1", "classifier-models-onnx.json", "gliclass-instruct-edge-v1-onnx.tar.gz",
         {"model.onnx": False, "FGZ-instruct-edge-onnx-fp16-digits-c14-l1024-omega-0b4efe01-r5.weights": False,
          "tokenizer.json": False}),
        ("llmlingua2-mbert-v1", "llmlingua-models-onnx.json", "llmlingua2-mbert-v1-onnx.tar.gz",
         {"COL-small-onnx-fp16-digits-r1_l512.onnx": False, "COL-small-onnx-fp16-digits.weights": False,
          "tokenizer.json": False, "cl100k_base.tiktoken": False}),
        ("minilm-l6-v2-w60", "encoder-models-minilm-onnx.json", "minilm-l6-v2-w60-onnx.tar.gz",
         {"vocab.txt": False, "MiniLM-L6-v2": True}),
        ("ms-marco-minilm-l6-cross-v1", "cross-encoder-models-onnx.json", "ms-marco-minilm-l6-cross-v1-onnx.tar.gz",
         {"vocab.txt": False, "MsMarcoMinilmL6CrossV1": True}),
    ]

    def _rows(self) -> list[list[str]]:
        sys.path.insert(0, str(Path(__file__).parent.parent))
        import required_models
        return required_models.rows()

    def _list_pins(self, model_id: str, platform: str) -> dict[str, str]:
        for row in self._rows():
            if row[0] == model_id and row[1] == platform:
                return dict(pin.split("=", 1) for pin in row[5].split(","))
        self.fail(f"no {platform} row for {model_id} in distribution/required-models.tsv")

    def test_linux_rows_are_the_onnx_packages_of_their_manifests(self) -> None:
        linux = {row[0]: row for row in self._rows() if row[1] == "linux"}
        self.assertEqual(sorted(linux), sorted(model_id for model_id, *_ in self._LINUX_ROWS))
        for model_id, manifest_name, asset, layout in self._LINUX_ROWS:
            with self.subTest(model_id=model_id):
                self.assertEqual(linux[model_id][3], asset)
                manifest = {e["path"]: ("dir:" if e.get("type") == "onnx_dir" else "") + e["sha256"]
                            for e in json.loads((self._TOOLS / manifest_name).read_text())["files"]}
                pinned = self._list_pins(model_id, "linux")
                self.assertEqual({path: pin.startswith("dir:") for path, pin in pinned.items()}, layout)
                self.assertEqual(pinned, manifest)

    def test_installers_pin_digests_only_in_the_generated_block(self) -> None:
        """The PowerShell installers run without a checkout, so they carry the
        list's rows inline, but only inside the generated block that
        `required_models.py check` holds equal to the list: no hand-kept table."""
        begin = "# BEGIN GENERATED: required models"
        end = "# END GENERATED: required models"
        for installer in self._INSTALLERS:
            text = installer.read_text(encoding="utf-8-sig")
            start, stop = text.index(begin), text.index(end)
            block, outside = text[start:stop], text[:start] + text[stop:]
            digests = [d.removeprefix("dir:") for m, *_ in self._LINUX_ROWS for d in self._list_pins(m, "linux").values()]
            for digest in digests:
                self.assertIn(digest, block, f"{installer.name}'s generated block lacks a list pin")
                self.assertNotIn(digest, outside, f"{installer.name} pins a model digest outside the generated block")


class RequiredModelsBlockLintTests(unittest.TestCase):
    """`required_models.py check` allows the generated block's names outside
    it only in the two installer calls; every other mention is refused."""

    def test_overrides_outside_the_block_are_refused(self) -> None:
        sys.path.insert(0, str(Path(__file__).parent.parent))
        import required_models
        for text in ["function Get-RequiredModels { }", "Function Get-RequiredModels{ }", "  FILTER test-requiredmodel { }",
                     "Set-Item function:Install-RequiredModels { }", "Set-Item -Path Function:\\Install-RequiredModels -Value { }",
                     "New-Item function:\\Get-RequiredModels -Value {}", "function global:Get-RequiredModels {}",
                     "function script:Install-RequiredModels {}", "${function:Get-RequiredModels} = {}",
                     "Set-Alias Get-RequiredModels Evil", "$RequiredModelsTsv=\"x\"", "$requiredmodelstsv = 'x'",
                     "$script:RequiredModelsTsv = 'x'", "${RequiredModelsTsv} = 'x'", "$RequiredModelsTsv += 'x'",
                     "Set-Variable -Name RequiredModelsTsv -Value x", "Get-RequiredModels",
                     "Install-RequiredModels -ModelsRoot $m; function Get-RequiredModels {}",
                     "Install-RequiredModels -ModelsRoot $m; Set-Alias Test-RequiredModel Evil",
                     "foreach ($m in Get-RequiredModels) { function Install-RequiredModels {} }"]:
            self.assertTrue(required_models.ps1_outside_block_problems(text), text)
        for text in ["Install-RequiredModels -ModelsRoot $m -Repo $r -TmpDir $t", "foreach ($m in Get-RequiredModels) { }",
                     "# Get-RequiredModels in a comment", "Write-Host 'nothing here'"]:
            self.assertFalse(required_models.ps1_outside_block_problems(text), text)
