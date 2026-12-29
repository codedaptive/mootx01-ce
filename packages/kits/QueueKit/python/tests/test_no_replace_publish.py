"""Python FilesystemBackend publish renames never replace an existing file
(QUEUEKIT_SPEC B-4, B-6, and the Rename row of the error model, § 6).

Each rename that publishes a file into a maildir directory refuses to replace
a destination that already exists: write (tmp/ to new/), drain claim (new/ to
cur/), and complete (the signal from tmp/ to done/, then the job from cur/ to
done/). A collision raises ``RenameFailed`` and both files are left as they
were. The one exception is the B-6 refusal move, which retires an undecodable
file from cur/ to done/: on a collision that file stays in cur/ and the drain
does not raise.

Python has no batch completion and no reclaim, and its claim is the single
step new/ to cur/.
"""

from __future__ import annotations

import os
from pathlib import Path

import pytest

from queuekit import (
    FilesystemBackend,
    HLC,
    Job,
    ObservationStatus,
    decode_job,
    filename_for_job,
)
from queuekit.errors import RenameFailed
from queuekit.filesystem_backend import _rename_no_replace


def make_job(
    job_id: str = "deadbeef000000000000000000000000",
    stream_id: str = "x",
    phys: int = 1,
    payload: bytes = b"",
) -> Job:
    # Same construction as test_dashed_job_id.make_job and
    # test_filesystem_backend.make_job. submitted_at fixes the HLC, so two jobs
    # with the same phys, stream and id share one file name.
    return Job(
        id=job_id,
        stream_id=stream_id,
        submitted_at=HLC(physical_time=phys, logical_count=0, node_id=1),
        priority=50,
        payload=payload,
        extensions={},
    )


def test_no_replace_publish_rejects_embedded_null_in_either_path(tmp_path: Path):
    source = tmp_path / "source"
    destination = tmp_path / "destination"
    source.write_bytes(b"source bytes")
    # ctypes must not truncate either path and rename the valid prefix instead.
    for src, dst in ((os.fsencode(source) + b"\x00suffix", destination),
                     (source, os.fsencode(destination) + b"\x00suffix")):
        with pytest.raises(ValueError, match="embedded null byte"):
            _rename_no_replace(src, dst)
        assert source.read_bytes() == b"source bytes"
        assert not destination.exists()


def test_second_write_of_same_file_name_throws_and_keeps_first(tmp_path: Path):
    # Stream "x" with id "a-b" and stream "x-a" with id "b" both produce the
    # file name "<hlc>-x-a-b" at the same submitted_at. The second write must
    # not replace the first job in new/.
    backend = FilesystemBackend(tmp_path)
    first = make_job(job_id="a-b", stream_id="x", phys=1, payload=b"first")
    second = make_job(job_id="b", stream_id="x-a", phys=1, payload=b"second")
    name = filename_for_job(first)
    assert filename_for_job(second) == name

    backend.write(first)
    with pytest.raises(RenameFailed):
        backend.write(second)

    assert os.listdir(backend.new_dir) == [name]
    survivor = decode_job((backend.new_dir / name).read_bytes())
    assert (survivor.id, survivor.stream_id, survivor.payload) == ("a-b", "x", b"first")
    # A write that fails its publish removes its own tmp/ file.
    assert os.listdir(backend.tmp_dir) == []


def test_duplicate_signal_publish_throws_and_keeps_existing_signal(tmp_path: Path):
    # complete() writes the signal to tmp/ and publishes it to done/. A signal
    # already in done/ must survive: the publish raises RenameFailed, the job
    # stays in cur/ unchanged, and no signal is left behind in tmp/.
    backend = FilesystemBackend(tmp_path)
    job = make_job(job_id="j", stream_id="s", payload=b"job")
    backend.write(job)
    backend.drain_available()
    name = filename_for_job(job)
    job_bytes = (backend.cur_dir / name).read_bytes()
    (backend.done_dir / "j.signal").write_bytes(b"occupant")

    with pytest.raises(RenameFailed):
        backend.complete("j", ObservationStatus.DONE, [])

    assert (backend.done_dir / "j.signal").read_bytes() == b"occupant"
    assert (backend.cur_dir / name).read_bytes() == job_bytes
    assert not (backend.tmp_dir / "j.signal").exists()


def test_claim_onto_existing_cur_file_throws_and_keeps_both(tmp_path: Path):
    # drain_available() claims new/<name> into cur/<name>. An occupant already
    # at cur/<name> must survive: the claim raises RenameFailed and the job
    # stays in new/ with its bytes unchanged.
    backend = FilesystemBackend(tmp_path)
    job = make_job(job_id="c", stream_id="s", payload=b"claim")
    backend.write(job)
    name = filename_for_job(job)
    job_bytes = (backend.new_dir / name).read_bytes()
    (backend.cur_dir / name).write_bytes(b"occupant")

    with pytest.raises(RenameFailed):
        backend.drain_available()

    assert (backend.cur_dir / name).read_bytes() == b"occupant"
    assert (backend.new_dir / name).read_bytes() == job_bytes


def test_complete_onto_existing_done_file_throws_and_keeps_both(tmp_path: Path):
    # complete() moves the claimed job from cur/<name> to done/<name>. An
    # occupant already at done/<name> must survive: the move raises
    # RenameFailed and the job stays in cur/ with its bytes unchanged.
    backend = FilesystemBackend(tmp_path)
    job = make_job(job_id="d", stream_id="s", payload=b"complete")
    backend.write(job)
    backend.drain_available()
    name = filename_for_job(job)
    job_bytes = (backend.cur_dir / name).read_bytes()
    (backend.done_dir / name).write_bytes(b"occupant")

    with pytest.raises(RenameFailed):
        backend.complete("d", ObservationStatus.DONE, [])

    assert (backend.done_dir / name).read_bytes() == b"occupant"
    assert (backend.cur_dir / name).read_bytes() == job_bytes
    assert not (backend.done_dir / f"{job.id}.signal").exists()


def test_refused_file_onto_existing_done_file_stays_without_throwing(tmp_path: Path):
    # An undecodable file in new/ is claimed into cur/, then retired to done/
    # (B-6). An occupant at done/<name> must survive. The refusal does not
    # raise: the file stays in cur/ and drain_available() returns nothing. A
    # raise here fails the test at the call.
    backend = FilesystemBackend(tmp_path)
    # The job named here is never written; only its file name is needed.
    name = filename_for_job(make_job(job_id="e", stream_id="s", phys=1))
    (backend.new_dir / name).write_bytes(b"not json")
    (backend.done_dir / name).write_bytes(b"occupant")

    assert backend.drain_available() == []

    assert (backend.done_dir / name).read_bytes() == b"occupant"
    assert (backend.cur_dir / name).read_bytes() == b"not json"
