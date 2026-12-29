from __future__ import annotations

from pathlib import Path

from .frontier_entries import frontier_entries
from .job import decode_job


def find_claimed_file(cur_dir: Path, job_id: str) -> str | None:
    for entry in sorted(frontier_entries(cur_dir, "find_claimed_file")):
        if not entry.endswith(f"-{job_id}"):
            continue
        try:
            job = decode_job((cur_dir / entry).read_bytes())
        except Exception:
            continue
        if job.id == job_id:
            return entry
    return None
