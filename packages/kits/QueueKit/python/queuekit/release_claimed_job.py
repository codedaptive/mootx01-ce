from __future__ import annotations

import os
from typing import TYPE_CHECKING, Callable

from .errors import JobNotFound, RenameFailed
from .find_claimed_file import find_claimed_file

if TYPE_CHECKING:
    from .filesystem_backend import FilesystemBackend


def release_claimed_job(backend: FilesystemBackend, job_id: str,
                        rename_no_replace: Callable[[str, str], None]) -> None:
    backend._validate_identifier(job_id)
    name = find_claimed_file(backend.cur_dir, job_id)
    if name is None:
        raise JobNotFound(job_id)
    src = backend.cur_dir / name
    dst = backend.new_dir / name
    try:
        rename_no_replace(str(src), str(dst))
    except FileNotFoundError as e:
        raise JobNotFound(job_id) from e
    except OSError as e:
        raise RenameFailed(f"{src} -> {dst}: {e}") from e
    try:
        dfd = os.open(str(backend.new_dir), os.O_RDONLY)
        try:
            os.fsync(dfd)
        finally:
            os.close(dfd)
    except OSError:
        pass
