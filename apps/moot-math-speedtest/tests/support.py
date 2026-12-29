"""Shared setup for the product-bench.py contract tests.

It loads product-bench.py once, as the module every test patches, and holds the
fake subprocess boundary (Call, FakeDaemon, Probe), the Run record and
run_probe. It is the folder's one support module, so it runs past 150 lines;
the tests and the vectors they prove are in test_product_bench.py. pytest's
default import mode puts tests/ on sys.path (tests/ has no __init__.py), so the
tests import it as `support`.
"""

from __future__ import annotations

import contextlib
import importlib.util
import io
import os
import signal
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from types import SimpleNamespace

import pytest

# product-bench.py has a hyphen in its name, so it is loaded from its path. Its
# `if __name__ == "__main__"` block does not run on this import.
ZONE = Path(__file__).resolve().parents[1]
_SPEC = importlib.util.spec_from_file_location("product_bench", ZONE / "product-bench.py")
assert _SPEC is not None and _SPEC.loader is not None
product_bench = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(product_bench)

# The product's catalog sits under the home these variables name (settled S-94,
# MOOT_MATH_SPEEDTEST_SPEC I-8). Each child must get all three inside the probe's
# temporary directory.
ISOLATION_KEYS = ("HOME", "CFFIXED_USER_HOME", "XDG_DATA_HOME")
# main() creates its TemporaryDirectory with this prefix.
TEMP_PREFIX = "mootx01-product-bench-"
FAKE_VERSION = "mootx01 mock-version"
FAKE_GIT_SHA = "0" * 40
SENTINEL_TEXT = "MOCK catalog sentinel written by the test fake of `db create`. Not a product catalog.\n"


def _is_under(path: str | Path, root: Path) -> bool:
    """True when path resolves to root itself or to a location inside it."""
    return Path(path).resolve().is_relative_to(root.resolve())


def _temp_root_from_argv(kind: str, argv: list[str]) -> Path | None:
    """The probe's TemporaryDirectory, read from the estate path it passes to the product.

    The estate is `<temp dir>/benchmark`, so its parent is the temporary directory.
    For `db create` the estate is the first argument that is not a flag, so a flag
    placed before it does not change the answer.
    """
    if kind == "db-create":
        estate = next((arg for arg in argv[3:] if not arg.startswith("-")), None)
    elif kind == "serve" and "--db" in argv:
        estate = argv[argv.index("--db") + 1]
    else:
        return None
    return None if estate is None else Path(estate).parent


@dataclass(frozen=True)
class Call:
    """One child process as the fake boundary saw it, with the environment it would inherit."""

    kind: str                  # "db-create", "serve", "version" or "git"
    argv: list[str]
    env: dict[str, str]        # ambient os.environ when the call passed no env=
    temp_root: Path | None     # the probe's TemporaryDirectory, as of this call
    temp_root_live: bool       # temp_root existed at the moment of the call
    sentinel_live: bool        # the MOCK sentinel existed inside temp_root at the call


class FakeDaemon:
    """Stands in for the serve Popen. It listens on nothing and records how it was stopped."""

    def __init__(self, returncode: int | None = None) -> None:
        self.stop_signals: list[int] = []
        self.waits = 0
        self.killed = False
        self.returncode = returncode

    def poll(self) -> int | None:
        return self.returncode

    def send_signal(self, sig: int) -> None:
        self.stop_signals.append(sig)

    def wait(self, timeout: float | None = None) -> int:
        self.waits += 1
        self.returncode = 0
        return 0

    def kill(self) -> None:
        self.killed = True
        self.returncode = -signal.SIGKILL


class Probe:
    """Records what main() asked the operating system to run, and answers each call."""

    def __init__(self, binary: Path, daemon_exit_status: int | None = None) -> None:
        self.binary = binary
        self.daemon_exit_status = daemon_exit_status
        self.calls: list[Call] = []
        self.daemons: list[FakeDaemon] = []
        self.temp_root: Path | None = None  # last probe TemporaryDirectory seen in an argv
        self.sentinel: Path | None = None   # where the fake `db create` wrote the MOCK sentinel

    def run(self, argv: list[str], *args: object, **kwargs: object) -> subprocess.CompletedProcess[str]:
        """Stands in for subprocess.run. Only git, `db create` and `--version` may run this way."""
        kind = self._kind(argv)
        call = self._record(kind, argv, kwargs.get("env"))  # type: ignore[arg-type]
        if kind == "git":
            return subprocess.CompletedProcess(argv, 0, stdout=f"{FAKE_GIT_SHA}\n", stderr="")
        if kind == "db-create":
            self._write_mock_sentinel(call.env)
            return subprocess.CompletedProcess(argv, 0, stdout="", stderr="")
        if kind == "version":
            return subprocess.CompletedProcess(argv, 0, stdout=f"{FAKE_VERSION}\n", stderr="")
        raise AssertionError(f"{kind} must be started with Popen, not run: {argv}")

    def popen(self, argv: list[str], *args: object, **kwargs: object) -> FakeDaemon:
        """Stands in for subprocess.Popen. Only the serve daemon may be started this way."""
        kind = self._kind(argv)
        if kind != "serve":
            raise AssertionError(f"{kind} must be started with run, not Popen: {argv}")
        self._record(kind, argv, kwargs.get("env"))  # type: ignore[arg-type]
        daemon = FakeDaemon(self.daemon_exit_status)
        self.daemons.append(daemon)
        return daemon

    def _kind(self, argv: list[str]) -> str:
        """Classify a child process. Any process the probe should not start fails the test."""
        if argv[0] == "git":
            return "git"
        if argv[0] == str(self.binary):
            if argv[1:3] == ["db", "create"]:
                return "db-create"
            if argv[1:2] == ["serve"]:
                return "serve"
            if argv[1:] == ["--version"]:
                return "version"
        raise AssertionError(f"unexpected child process outside the fake boundary: {argv}")

    def _record(self, kind: str, argv: list[str], env: dict[str, str] | None) -> Call:
        """Snapshot one call. A call with no env= inherits the ambient environment, which the test poisons."""
        child_env = dict(os.environ) if env is None else dict(env)
        if kind == "git":
            # Git is outside the isolation contract, so it is recorded without a temp dir.
            call = Call(kind, list(argv), child_env, None, False, False)
            self.calls.append(call)
            return call
        root = _temp_root_from_argv(kind, argv)
        if root is not None:
            self.temp_root = root
        temp_root = self.temp_root
        temp_root_live = temp_root is not None and temp_root.is_dir()
        sentinel_live = (
            self.sentinel is not None
            and temp_root is not None
            and self.sentinel.exists()
            and _is_under(self.sentinel, temp_root)
        )
        call = Call(kind, list(argv), child_env, temp_root, temp_root_live, sentinel_live)
        self.calls.append(call)
        return call

    def _write_mock_sentinel(self, env: dict[str, str]) -> None:
        """The fake `db create` writes a labelled MOCK file under the HOME it was given."""
        home = env.get("HOME")
        if not home:
            return
        self.sentinel = Path(home) / "mock-catalog" / "MOCK-CATALOG-SENTINEL.txt"
        self.sentinel.parent.mkdir(parents=True, exist_ok=True)
        self.sentinel.write_text(SENTINEL_TEXT)


@dataclass
class Run:
    """What one run of main() produced."""

    returncode: int
    stdout: str
    probe: Probe
    out: Path

    def only(self, kind: str) -> Call:
        """The single call of this kind. The test fails if the probe made none or several."""
        matches = [call for call in self.probe.calls if call.kind == kind]
        assert len(matches) == 1, f"expected one {kind} call, saw {[c.argv for c in self.probe.calls]}"
        return matches[0]


def _fake_rpc(port: int, request_id: int, tool: str, arguments: dict[str, object]) -> dict[str, object]:
    """Stands in for call(): a JSON-RPC success with no content, so no daemon is needed."""
    return {"jsonrpc": "2.0", "id": request_id, "result": {"content": []}}


def run_probe(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, *, probe: Probe | None = None,
) -> Run:
    """Run the real main() once against the fake boundary, with the ambient home poisoned."""
    # Poison first: a child that inherits the ambient environment gets a path under
    # tmp_path, never the developer's real home.
    for key in ISOLATION_KEYS:
        monkeypatch.setenv(key, str(tmp_path / "ambient-poison" / key))

    binary_dir = tmp_path / "bin"
    binary_dir.mkdir()
    binary = binary_dir / "mootx01"
    binary.write_bytes(b"placeholder: the fake boundary never executes this file\n")
    binary = binary.resolve()
    out = tmp_path / "out" / "report.json"

    if probe is None:
        probe = Probe(binary)
    monkeypatch.setattr(product_bench, "subprocess", SimpleNamespace(
        run=probe.run,
        Popen=probe.popen,
        DEVNULL=subprocess.DEVNULL,
        TimeoutExpired=subprocess.TimeoutExpired,
    ))
    monkeypatch.setattr(product_bench, "require_free_port", lambda port: None)
    if probe.daemon_exit_status is None:
        monkeypatch.setattr(product_bench, "wait_for_port", lambda port, process, timeout=120.0: None)
    monkeypatch.setattr(product_bench, "call", _fake_rpc)
    monkeypatch.setattr(sys, "argv", [
        "product-bench.py", "--binary", str(binary), "--out", str(out), "--quick",
    ])
    stdout = io.StringIO()
    with contextlib.redirect_stdout(stdout):
        returncode = product_bench.main()
    return Run(returncode, stdout.getvalue(), probe, out)
