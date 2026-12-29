"""Unit tests for the LLMLingua export's product-shaped windows."""

import importlib.util
import sys
import types
from pathlib import Path

import pytest

SCRIPT = Path(__file__).resolve().parent.parent / "export-llmlingua-coreai.py"


def stand_ins() -> dict[str, types.ModuleType]:
    torch = types.ModuleType("torch")
    torch.nn = types.SimpleNamespace(Module=object)
    stats = types.ModuleType("scipy.stats")
    stats.spearmanr = None
    scipy = types.ModuleType("scipy")
    scipy.stats = stats
    return {"torch": torch, "transformers": types.ModuleType("transformers"),
            "numpy": types.ModuleType("numpy"), "scipy": scipy, "scipy.stats": stats}


@pytest.fixture
def export(monkeypatch):
    missing = {n for n in ("torch", "transformers", "numpy", "scipy") if importlib.util.find_spec(n) is None}
    for name, module in stand_ins().items():
        if name.split(".")[0] in missing:
            monkeypatch.setitem(sys.modules, name, module)
    spec = importlib.util.spec_from_file_location("export_llmlingua_coreai", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@pytest.mark.parametrize("is_xlm, body, head, eos_at, eos, count, pad", [
    (True, [7, 8, 9], [0, 7, 8, 9, 2, 1], 4, 2, 5, 1),
    (False, [7, 8, 9], [101, 7, 8, 9, 102, 0], 4, 102, 5, 0),
    (True, list(range(10, 610)), [0, 10, 11, 12], 511, 2, 512, 1),
    (False, list(range(10, 610)), [101, 10, 11, 12], 511, 102, 512, 0),
])
def test_windows_use_tokenizer_boundary_ids(export, is_xlm, body, head, eos_at, eos, count, pad):
    def tokenizer(text, add_special_tokens):
        assert add_special_tokens is False
        return {"input_ids": body}

    out = export.windows(tokenizer, is_xlm, ["extra paragraph"])

    assert len(out) == 5
    for ids, active in out:
        assert len(ids) == 512
        assert ids[:len(head)] == head
        assert ids[eos_at] == eos
        assert active == count
        assert set(ids[count:]) <= {pad}
