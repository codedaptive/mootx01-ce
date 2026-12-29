from __future__ import annotations

from pathlib import Path
from typing import Protocol


class ReleaseGh(Protocol):
    def release_assets(self, tag: str) -> list[dict] | None: ...

    def create_release(self, tag: str) -> None: ...

    def upload_asset(self, tag: str, path: Path) -> None: ...
