"""Unit tests for the coreai-core optimization version gate."""

import sys
from pathlib import Path
from unittest.mock import call, patch

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from coreai_optimize import coreai_optimize


class FakeProgram:
    def __init__(self):
        self.optimize_calls = 0

    def optimize(self):
        self.optimize_calls += 1


@pytest.mark.parametrize("version", ["1.0.0b2", "1.0.0a9", "0.9.5", "0.4"])
def test_older_versions_optimize_once_and_return_version(version):
    program = FakeProgram()
    with patch("importlib.metadata.version", return_value=version) as lookup:
        assert coreai_optimize(program) == version
    lookup.assert_called_once_with("coreai-core")
    assert program.optimize_calls == 1


@pytest.mark.parametrize(
    "version",
    ["1.0.0b3", "1.0.0b4", "1.0.0b10", "1.0.0rc1", "1.0.0", "1.0", "1.0.1", "2.0.0"],
)
def test_current_versions_do_not_optimize_and_return_version(version):
    program = FakeProgram()
    with patch("importlib.metadata.version", return_value=version) as lookup:
        assert coreai_optimize(program) == version
    lookup.assert_called_once_with("coreai-core")
    assert program.optimize_calls == 0


@pytest.mark.parametrize("version", ["1.0.0.dev1", "", "1.0.0-b3", "banana", "1.0.0b"])
def test_invalid_versions_raise_naming_repr_without_optimizing(version):
    program = FakeProgram()
    with patch("importlib.metadata.version", return_value=version) as lookup:
        with pytest.raises(ValueError) as exc:
            coreai_optimize(program)
    lookup.assert_called_once_with("coreai-core")
    assert repr(version) in str(exc.value)
    assert program.optimize_calls == 0


def test_reads_version_on_every_call():
    program = FakeProgram()
    with patch("importlib.metadata.version", side_effect=["1.0.0b2", "1.0.0b3"]) as lookup:
        assert coreai_optimize(program) == "1.0.0b2"
        assert program.optimize_calls == 1
        assert coreai_optimize(program) == "1.0.0b3"
        assert program.optimize_calls == 1
    assert lookup.call_args_list == [call("coreai-core"), call("coreai-core")]
