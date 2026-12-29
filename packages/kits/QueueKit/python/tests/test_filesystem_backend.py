"""Python QueueKit wire-format, facade, and FilesystemBackend tests
(QUEUEKIT_SPEC I-2, I-3, B-1 to B-7, C-7).

Covers wire-format helpers (base64url, HLC format, filename spec), the QueueKit
facade (send, drain, reply), and FilesystemBackend operations (maildir init,
drain ordering, stale-tmp cleanup).
"""

from __future__ import annotations

import json
import os
import tempfile
from pathlib import Path

import pytest

from queuekit import (
    Job,
    HLC,
    ArtifactRef,
    ObservationStatus,
    QueueKit,
    FilesystemBackend,
    base64url_encode,
    base64url_decode,
    sortable_hlc,
    filename_for_job,
    encode_job,
    decode_job,
)
from queuekit.errors import InvalidTerminalStatus, JobNotFound, InvalidIdentifier


def make_job(
    job_id: str = "deadbeef000000000000000000000000",
    stream_id: str = "x",
    phys: int = 1, logical: int = 0, node: int = 1,
    payload: bytes = b"",
    extensions: dict | None = None,
) -> Job:
    return Job(
        id=job_id,
        stream_id=stream_id,
        submitted_at=HLC(physical_time=phys, logical_count=logical, node_id=node),
        priority=50,
        payload=payload,
        extensions=extensions or {},
    )


def test_base64url_no_padding():
    cases = [(b"", ""), (b"\xff", "_w"), (b"\xfb\xff", "-_8")]
    for data, expected in cases:
        assert base64url_encode(data) == expected
        assert base64url_decode(expected) == data


def test_sortable_hlc_format():
    h = HLC(physical_time=1747526400000, logical_count=0,
            node_id=-559038737)  # 0xDEADBEEF as signed int32
    assert sortable_hlc(h) == "0001747526400000-00000000-3735928559"


def test_filename_matches_spec():
    job = make_job(
        job_id="deadbeef000000000000000000000000",
        stream_id="my-stream",
        phys=1747526400000, logical=0, node=-559038737,
    )
    assert filename_for_job(job) == (
        "0001747526400000-00000000-3735928559-my-stream-"
        "deadbeef000000000000000000000000")


def test_job_round_trip():
    j = make_job(extensions={"k": "v"})
    encoded = encode_job(j)
    decoded = decode_job(encoded)
    assert decoded.id == j.id
    assert decoded.stream_id == j.stream_id
    assert decoded.submitted_at == j.submitted_at
    assert decoded.priority == j.priority
    assert decoded.payload == j.payload
    assert decoded.extensions == j.extensions


def test_maildir_init_creates_four():
    with tempfile.TemporaryDirectory() as tmp:
        QueueKit(tmp)
        for d in ("tmp", "new", "cur", "done"):
            assert (Path(tmp) / d).is_dir()


def test_send_then_drain():
    with tempfile.TemporaryDirectory() as tmp:
        kit = QueueKit(tmp)
        kit.send(make_job(payload=b"hi"))
        claimed = kit.drain()
        assert len(claimed) == 1
        assert claimed[0][0].payload == b"hi"
        assert len(list((Path(tmp) / "new").iterdir())) == 0
        assert len(list((Path(tmp) / "cur").iterdir())) == 1


def test_reply_writes_signal_before_rename():
    with tempfile.TemporaryDirectory() as tmp:
        kit = QueueKit(tmp)
        job = make_job()
        kit.send(job)
        kit.drain()
        kit.reply(job.id, ObservationStatus.DONE, [])
        assert (Path(tmp) / "done" / f"{job.id}.signal").exists()


def test_reply_rejects_non_terminal():
    with tempfile.TemporaryDirectory() as tmp:
        kit = QueueKit(tmp)
        with pytest.raises(InvalidTerminalStatus):
            kit.reply("x", ObservationStatus.RUNNING, [])


def test_reply_not_found():
    with tempfile.TemporaryDirectory() as tmp:
        kit = QueueKit(tmp)
        with pytest.raises(JobNotFound):
            kit.reply("deadbeef" * 4, ObservationStatus.DONE, [])


def test_drain_in_hlc_order():
    with tempfile.TemporaryDirectory() as tmp:
        kit = QueueKit(tmp)
        later = make_job(job_id="b" * 32, phys=200)
        earlier = make_job(job_id="a" * 32, phys=100)
        kit.send(later)
        kit.send(earlier)
        claimed = kit.drain()
        assert len(claimed) == 2
        assert claimed[0][0].submitted_at.physical_time == 100
        assert claimed[1][0].submitted_at.physical_time == 200


def test_stale_tmp_cleanup_on_reinit():
    with tempfile.TemporaryDirectory() as tmp:
        kit = FilesystemBackend(tmp)
        stale = Path(tmp) / "tmp" / "stale-file"
        stale.write_bytes(b"stale")
        old = (Path(tmp).stat().st_mtime) - 600
        os.utime(str(stale), (old, old))
        FilesystemBackend(tmp)
        assert not stale.exists()


def test_job_file_mode_is_0o600():
    """Job files must be owner read/write only (0o600).

    Job files carry encoded payloads (estate paths, content) and must not be
    group- or world-readable. This test verifies the file mode after write()
    creates the job in new/ via atomic rename from tmp/.
    """
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        job = make_job(payload=b"secret-data")
        backend.write(job)
        files = list((Path(tmp) / "new").iterdir())
        assert len(files) == 1, "expected one job file in new/"
        mode = files[0].stat().st_mode & 0o777
        assert mode == 0o600, f"job file mode must be 0o600, got 0o{mode:o}"


def test_signal_file_mode_is_0o600():
    """Signal files must be owner read/write only (0o600), matching job files.

    Signal files are written by complete() before the job is moved to done/.
    They carry completion metadata and must not be group- or world-readable.
    """
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        job = make_job()
        backend.write(job)
        backend.drain_available()
        backend.complete(job.id, ObservationStatus.DONE, [])
        signal = Path(tmp) / "done" / f"{job.id}.signal"
        assert signal.exists(), "signal file must exist after complete()"
        mode = signal.stat().st_mode & 0o777
        assert mode == 0o600, f"signal file mode must be 0o600, got 0o{mode:o}"


# --- Identifier validation ---

def make_unsafe_job(stream_id: str = "encode", job_id: str = "abc123") -> Job:
    """Build a minimal Job with the given raw stream_id and job_id strings."""
    return Job(
        id=job_id,
        stream_id=stream_id,
        submitted_at=HLC(physical_time=1, logical_count=0, node_id=1),
        priority=50,
        payload=b"",
        extensions={},
    )


def test_rejects_dotdot_stream_id():
    # ".." as a stream_id would escape the queue root via path traversal
    # when embedded in the job filename.
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        job = make_unsafe_job(stream_id="..")
        with pytest.raises(InvalidIdentifier):
            backend.write(job)


def test_rejects_dotdot_job_id():
    # ".." as a job id would escape the queue root in signal file paths
    # (e.g. "..".signal resolved against done/).
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        job = make_unsafe_job(job_id="..")
        with pytest.raises(InvalidIdentifier):
            backend.write(job)


def test_rejects_forward_slash_in_stream_id():
    # "/" injects a directory separator into the filename component.
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        job = make_unsafe_job(stream_id="evil/stream")
        with pytest.raises(InvalidIdentifier):
            backend.write(job)


def test_rejects_backslash_in_job_id():
    # "\\" is the Windows path separator; reject to maintain cross-platform safety.
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        job = make_unsafe_job(job_id="bad\\id")
        with pytest.raises(InvalidIdentifier):
            backend.write(job)


def test_rejects_absolute_path_as_stream_id():
    # An absolute path starts with "/" — caught by the separator check.
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        job = make_unsafe_job(stream_id="/etc/passwd")
        with pytest.raises(InvalidIdentifier):
            backend.write(job)


def test_rejects_control_character_in_job_id():
    # Control characters (0x00–0x1F) produce problematic filenames.
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        job = make_unsafe_job(job_id="bad\x01id")
        with pytest.raises(InvalidIdentifier):
            backend.write(job)


def test_accepts_legitimate_identifiers():
    # 32-char hex job ids and kebab-case stream names must not be rejected.
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        job = make_unsafe_job(
            stream_id="encode-corpus",
            job_id="a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4",
        )
        backend.write(job)  # must not raise
        results = backend.drain_available()
        assert len(results) == 1


# --- Identifier length limit (SPEC § 6) ---

# The widest HLC the field types allow: 43 characters rendered.
WIDEST_HLC = HLC(physical_time=-(2**63), logical_count=-(2**31), node_id=-1)


def at_widest_hlc(stream_id: str, job_id: str) -> Job:
    return Job(
        id=job_id,
        stream_id=stream_id,
        submitted_at=WIDEST_HLC,
        priority=50,
        payload=b"",
        extensions={},
    )


def test_bound_is_the_claim_name_budget():
    from queuekit import MAX_CLAIM_IDENTIFIER_UTF8_BYTES, MAX_STREAM_ID_UTF8_BYTES, sortable_hlc
    assert MAX_CLAIM_IDENTIFIER_UTF8_BYTES == 177
    assert MAX_STREAM_ID_UTF8_BYTES == 176
    assert len(sortable_hlc(WIDEST_HLC)) == 43
    assert 33 + len(sortable_hlc(WIDEST_HLC)) + 2 + MAX_CLAIM_IDENTIFIER_UTF8_BYTES == 255


def test_accepts_centroid_checkpoint_job_id():
    # GeniusLocusKit's lane centroid checkpoint id, "lane:" plus a 64-character
    # sha256 hex, is 69 bytes; on its stream it writes and drains at the
    # widest HLC.
    job_id = "lane:" + "0123456789abcdef" * 4
    assert len(job_id.encode("utf-8")) == 69
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        backend.write(at_widest_hlc("p05-container-centroids", job_id))
        assert [j.id for j, _ in backend.drain_available()] == [job_id]


def test_rejects_stream_id_over_limit():
    # A stream over the lease bound is over the combined bound with any job id.
    from queuekit import MAX_STREAM_ID_UTF8_BYTES
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        with pytest.raises(InvalidIdentifier):
            backend.write(make_unsafe_job(stream_id="s" * (MAX_STREAM_ID_UTF8_BYTES + 1)))
        assert os.listdir(backend.new_dir) == []


def test_stream_limit_counts_utf8_bytes():
    # 88 two-byte scalars and a 2-byte job id are 178 bytes: refused although
    # only 90 characters.
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        with pytest.raises(InvalidIdentifier):
            backend.write(make_unsafe_job(stream_id="é" * 88, job_id="jj"))
        assert os.listdir(backend.new_dir) == []


def test_rejects_job_id_over_limit():
    # The stream "encode" is 6 bytes; this job id puts the pair one byte over.
    from queuekit import MAX_CLAIM_IDENTIFIER_UTF8_BYTES
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        with pytest.raises(InvalidIdentifier):
            backend.write(make_unsafe_job(job_id="j" * (MAX_CLAIM_IDENTIFIER_UTF8_BYTES - 6 + 1)))
        assert os.listdir(backend.new_dir) == []


def test_rejects_one_byte_over_the_bound():
    # S + J = 178 at the widest HLC.
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        with pytest.raises(InvalidIdentifier):
            backend.write(at_widest_hlc("s" * 89, "a" * 89))
        assert os.listdir(backend.new_dir) == []


def test_at_the_bound_writes_and_drains():
    # S + J = 177 at the widest HLC: the claim name is exactly NAME_MAX.
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        job = at_widest_hlc("s" * 89, "a" * 88)
        backend.write(job)
        assert [j.id for j, _ in backend.drain_available()] == [job.id]


def test_rejects_dotdot_job_id_on_complete():
    # complete() constructs a signal file path from the job id;
    # ".." would escape done/.
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        with pytest.raises(InvalidIdentifier):
            backend.complete("..", ObservationStatus.DONE, [])


def test_rejects_forward_slash_job_id_on_complete():
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        with pytest.raises(InvalidIdentifier):
            backend.complete("a/b", ObservationStatus.DONE, [])


def test_drain_logs_one_line_per_retired_refused_job(caplog):
    """QUEUEKIT_SPEC B-6: the drain that retires a job file
    it refused logs one line naming the file, never its content."""
    import logging
    with tempfile.TemporaryDirectory() as tmp:
        kit = FilesystemBackend(tmp)
        kit.write(make_job(job_id="good" + "0" * 28, phys=1))
        kit.write(make_job(job_id="bad" + "0" * 29, phys=2))
        name = next(n for n in os.listdir(kit.new_dir) if "bad" in n)
        (kit.new_dir / name).write_bytes(b'{"secret-content-marker":')
        with caplog.at_level(logging.DEBUG, logger="queuekit"):
            drained = kit.drain_available()
            assert [j.id for j, _ in drained] == ["good" + "0" * 28]
            lines = [r.getMessage() for r in caplog.records if r.name.startswith("queuekit")]
            assert lines == [f"retired refused job file to done/: {name}"]
            assert caplog.records[-1].levelno == logging.ERROR
            assert "secret" not in caplog.text
            assert kit.drain_available() == []
            lines = [r.getMessage() for r in caplog.records if r.name.startswith("queuekit")]
            assert len(lines) == 1


def test_all_streams_drain_logs_one_line_for_refused_file_collision(tmp_path, caplog):
    """A B-6 done/ collision preserves both files and does not stop the drain."""
    import logging
    kit = FilesystemBackend(tmp_path)
    # The poison sorts first, so returning the valid job proves continuation.
    good_job = make_job(job_id="good" + "0" * 28, phys=2)
    poison_job = make_job(job_id="bad" + "0" * 29, phys=1)
    kit.write(good_job)
    kit.write(poison_job)
    name = filename_for_job(poison_job)
    poison_bytes = b'{"secret-content-marker":'
    occupant_bytes = b"existing done/ occupant"
    (kit.new_dir / name).write_bytes(poison_bytes)
    (kit.done_dir / name).write_bytes(occupant_bytes)

    with caplog.at_level(logging.DEBUG, logger="queuekit"):
        drained = kit.drain_available()
        assert [job.id for job, _ in drained] == [good_job.id]
        assert (kit.cur_dir / name).read_bytes() == poison_bytes
        assert not (kit.new_dir / name).exists()
        assert (kit.done_dir / name).read_bytes() == occupant_bytes
        records = [record for record in caplog.records if record.name == "queuekit"]
        assert [record.getMessage() for record in records] == [
            f"refused job file not retired: done/ already holds {name}"
        ]
        assert records[0].levelno == logging.ERROR
        assert "secret" not in caplog.text
        assert kit.drain_available() == []
        assert [record for record in caplog.records if record.name == "queuekit"] == records


@pytest.mark.skipif(os.geteuid() == 0, reason="root bypasses done/ directory permissions")
def test_all_streams_drain_logs_one_line_when_refused_file_move_fails(tmp_path, caplog):
    """A B-6 permission failure logs once and does not stop the drain."""
    import errno
    import logging
    kit = FilesystemBackend(tmp_path)
    # The poison sorts first, so returning the valid job proves continuation.
    good_job = make_job(job_id="good" + "0" * 28, phys=2)
    poison_job = make_job(job_id="bad" + "0" * 29, phys=1)
    kit.write(good_job)
    kit.write(poison_job)
    name = filename_for_job(poison_job)
    poison_bytes = b'{"secret-content-marker":'
    (kit.new_dir / name).write_bytes(poison_bytes)
    kit.done_dir.chmod(0o555)
    try:
        with caplog.at_level(logging.DEBUG, logger="queuekit"):
            drained = kit.drain_available()
        assert [job.id for job, _ in drained] == [good_job.id]
        assert (kit.cur_dir / name).read_bytes() == poison_bytes
        assert not (kit.new_dir / name).exists()
        assert not (kit.done_dir / name).exists()
        records = [record for record in caplog.records if record.name == "queuekit"]
        assert [record.getMessage() for record in records] == [
            f"refused job file not retired: move to done/ failed (errno {errno.EACCES}) for {name}"
        ]
        assert records[0].levelno == logging.ERROR
        assert "secret" not in caplog.text
    finally:
        kit.done_dir.chmod(0o755)


def test_all_streams_drain_logs_one_line_when_done_directory_is_missing(tmp_path, caplog):
    """A B-6 ENOENT with the refused source present logs once and continues."""
    import errno
    import logging
    kit = FilesystemBackend(tmp_path)
    # The poison sorts first, so returning the valid job proves continuation.
    good_job = make_job(job_id="good" + "0" * 28, phys=2)
    poison_job = make_job(job_id="bad" + "0" * 29, phys=1)
    kit.write(good_job)
    kit.write(poison_job)
    name = filename_for_job(poison_job)
    poison_bytes = b'{"secret-content-marker":'
    (kit.new_dir / name).write_bytes(poison_bytes)
    kit.done_dir.rmdir()

    with caplog.at_level(logging.DEBUG, logger="queuekit"):
        drained = kit.drain_available()
    assert [job.id for job, _ in drained] == [good_job.id]
    assert (kit.cur_dir / name).read_bytes() == poison_bytes
    assert not (kit.new_dir / name).exists()
    assert not kit.done_dir.exists()
    records = [record for record in caplog.records if record.name == "queuekit"]
    assert [record.getMessage() for record in records] == [
        f"refused job file not retired: move to done/ failed (errno {errno.ENOENT}) for {name}"
    ]
    assert records[0].levelno == logging.ERROR
    assert "secret" not in caplog.text


def test_all_streams_drain_is_silent_when_refused_file_move_finds_no_entry(
    tmp_path, caplog, monkeypatch
):
    """A B-6 ENOENT is silent when another drainer has retired the source."""
    import logging
    import queuekit.filesystem_backend as filesystem_backend
    kit = FilesystemBackend(tmp_path)
    # The poison sorts first, so returning the valid job proves continuation.
    good_job = make_job(job_id="good" + "0" * 28, phys=2)
    poison_job = make_job(job_id="bad" + "0" * 29, phys=1)
    kit.write(good_job)
    kit.write(poison_job)
    name = filename_for_job(poison_job)
    poison_bytes = b'{"secret-content-marker":'
    (kit.new_dir / name).write_bytes(poison_bytes)
    real_rename_no_replace = filesystem_backend._rename_no_replace

    def retire_source_before_rename(src, dst):
        # Leave claims untouched; only the retirement loses its source race.
        if Path(dst).parent == kit.done_dir:
            Path(src).unlink()
        return real_rename_no_replace(src, dst)

    monkeypatch.setattr(filesystem_backend, "_rename_no_replace", retire_source_before_rename)
    with caplog.at_level(logging.DEBUG, logger="queuekit"):
        drained = kit.drain_available()
    assert [job.id for job, _ in drained] == [good_job.id]
    assert not (kit.cur_dir / name).exists()
    assert not (kit.new_dir / name).exists()
    assert kit.done_dir.is_dir()
    assert not (kit.done_dir / name).exists()
    assert [record for record in caplog.records if record.name == "queuekit"] == []


def test_a_not_retired_line_names_the_errno(caplog):
    import errno
    import logging
    from queuekit.filesystem_backend import _log_refused_job_not_retired
    name = "a\nretired x"
    escaped_name = "a\\u{a}retired\\u{20}x"
    with caplog.at_level(logging.DEBUG, logger="queuekit"):
        _log_refused_job_not_retired(name, 13)
        _log_refused_job_not_retired(name, errno.EEXIST)
        _log_refused_job_not_retired(name, None)
    records = [record for record in caplog.records if record.name == "queuekit"]
    assert [record.getMessage() for record in records] == [
        f"refused job file not retired: move to done/ failed (errno 13) for {escaped_name}",
        f"refused job file not retired: done/ already holds {escaped_name}",
        f"refused job file not retired: move to done/ failed (no errno) for {escaped_name}",
    ]
    assert all(record.levelno == logging.ERROR for record in records)


def test_a_foreign_file_name_is_escaped_in_the_log_line():
    from queuekit.filesystem_backend import _escaped_name
    assert _escaped_name("0001-s-ab_c.d") == "0001-s-ab_c.d"
    assert _escaped_name("a\nretired x") == "a\\u{a}retired\\u{20}x"
    assert _escaped_name("é") == "\\u{e9}"
    assert _escaped_name("\udcff") == "\\u{dcff}"
