"""Contract tests for product-bench.py's subprocess boundary.

The probe starts the shipped product binary as child processes: `db create`,
`serve` (a Popen daemon) and `--version`. It also runs `git` for the report.
These tests run the real main() and replace only:

- the subprocess boundary, on the product module's `subprocess` name only,
- the free-port check and the JSON-RPC call,
- the wait-for-port check, except in vector 5, which runs the real check.

The product binary is never executed and no socket is opened. In vector 5,
the real wait-for-port check sees the daemon exit before opening a socket. A
child process outside the fake subprocess boundary fails the test.

Test vectors (the brief's contract):

1. The `db create` argv includes `--no-encrypt`.
2. `db create`, `serve` and `--version` each receive HOME, CFFIXED_USER_HOME
   and XDG_DATA_HOME inside the probe's live TemporaryDirectory. The ambient
   values are poisoned before the run, so an inherited value fails.
3. `--version` runs while that TemporaryDirectory still exists.
4. main() returns 0 and prints `wrote <out>`, the daemon is stopped, and the
   MOCK catalog sentinel written by the fake `db create` exists inside the
   live temporary directory while the daemon runs and is gone afterwards.
5. A daemon that exits before listening aborts the run, is stopped and waited
   for, and leaves neither the temporary directory nor a report; --version does
   not run.

The sentinel is a labelled MOCK. Passing these tests shows the probe's argv and
environment contract only. It does not validate the real product's catalog,
its encryption or its daemon.
"""

from __future__ import annotations

import json
import signal
from pathlib import Path

import pytest

from support import FAKE_VERSION, ISOLATION_KEYS, TEMP_PREFIX, Probe, _is_under, run_probe


def test_db_create_argv_includes_no_encrypt(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """Vector 1: the disposable estate is created with --no-encrypt (K-560)."""
    create = run_probe(tmp_path, monkeypatch).only("db-create")
    assert "--no-encrypt" in create.argv[3:], f"db create argv lacks --no-encrypt: {create.argv}"


@pytest.mark.parametrize("kind", ["db-create", "serve", "version"])
def test_product_subprocess_env_points_inside_live_temporary_home(
    kind: str, tmp_path: Path, monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Vector 2: each product child gets the three home variables inside the probe's temporary directory."""
    call = run_probe(tmp_path, monkeypatch).only(kind)
    assert call.temp_root is not None, f"{kind}: no probe temporary directory identified from {call.argv}"
    assert call.temp_root.name.startswith(TEMP_PREFIX), (
        f"{kind}: {call.temp_root} is not the probe's temporary directory"
    )
    for key in ISOLATION_KEYS:
        value = call.env.get(key)
        assert value is not None, f"{kind}: {key} is not in the child environment"
        assert _is_under(value, call.temp_root), (
            f"{kind}: {key}={value} is outside the probe's temporary directory {call.temp_root}"
        )


def test_version_probe_runs_while_temporary_directory_is_live(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Vector 3: --version runs before the probe's temporary directory is removed."""
    version = run_probe(tmp_path, monkeypatch).only("version")
    assert version.temp_root_live, (
        f"--version ran after its temporary directory {version.temp_root} was removed"
    )


def test_main_returns_zero_prints_output_stops_daemon_and_scopes_mock_sentinel(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Vector 4: a successful run prints its output and stops the daemon.

    The MOCK sentinel must live only inside the probe's temporary directory: it
    is live while the daemon runs and gone once main() returns.
    """
    run = run_probe(tmp_path, monkeypatch)
    assert run.returncode == 0
    assert run.stdout == f"wrote {run.out}\n"
    assert json.loads(run.out.read_text())["binary_version"] == FAKE_VERSION

    assert len(run.probe.daemons) == 1, f"expected one serve daemon, saw {len(run.probe.daemons)}"
    daemon = run.probe.daemons[0]
    assert daemon.stop_signals == [signal.SIGTERM], f"daemon stop signals: {daemon.stop_signals}"
    assert daemon.waits >= 1 and not daemon.killed, "daemon was not waited for cleanly"

    temp_root = run.only("db-create").temp_root
    sentinel = run.probe.sentinel
    assert sentinel is not None, "fake db create wrote no MOCK sentinel: HOME was not in its environment"
    assert temp_root is not None and _is_under(sentinel, temp_root), (
        f"MOCK sentinel {sentinel} was written outside the probe's temporary directory {temp_root}"
    )
    assert run.only("serve").sentinel_live, "MOCK sentinel was not live while the daemon ran"
    assert not sentinel.exists(), "MOCK sentinel survived main()"
    assert not temp_root.exists(), "probe temporary directory survived main()"


def test_daemon_exits_before_listening_aborts_and_cleans_up(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Vector 5: an early daemon exit aborts the run and cleans up."""
    probe = Probe((tmp_path / "bin" / "mootx01").resolve(), daemon_exit_status=17)
    with pytest.raises(RuntimeError, match="daemon exited early with status 17"):
        run_probe(tmp_path, monkeypatch, probe=probe)

    assert len(probe.daemons) == 1
    daemon = probe.daemons[0]
    assert daemon.stop_signals == [signal.SIGTERM]
    assert daemon.waits >= 1 and not daemon.killed
    creates = [call for call in probe.calls if call.kind == "db-create"]
    assert len(creates) == 1
    temp_root = creates[0].temp_root
    assert temp_root is not None and not temp_root.exists()
    assert not (tmp_path / "out" / "report.json").exists()
    assert not any(call.kind == "version" for call in probe.calls)
