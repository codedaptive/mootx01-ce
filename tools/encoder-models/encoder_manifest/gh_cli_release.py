from __future__ import annotations

import json
import subprocess
from pathlib import Path

from .manifest_error import ManifestError


class GhCliRelease:
    def __init__(self, repo: str, target: str, run=subprocess.run):
        self._repo = repo
        self._target = target
        self._run = run

    def _release(self, command: str, *args: str) -> str | None:
        try:
            result = self._run(["gh", "release", command, *args], capture_output=True, text=True, check=False)
        except OSError as error:
            raise ManifestError(str(error)) from error
        if not result.returncode:
            return result.stdout
        if command == "view" and "release not found" in result.stderr:
            return None
        raise ManifestError(result.stderr.strip())

    def release_assets(self, tag: str) -> list[dict] | None:
        output = self._release("view", tag, "-R", self._repo, "--json", "assets")
        if output is None:
            return None
        try:
            assets = json.loads(output)["assets"]
        except (ValueError, KeyError, TypeError) as error:
            raise ManifestError(f"{tag}: invalid gh release response: {error}") from error
        if not isinstance(assets, list):
            raise ManifestError(f"{tag}: expected an assets list from gh")
        return assets

    def create_release(self, tag: str) -> None:
        self._release("create", tag, "-R", self._repo, "--prerelease", "--latest=false",
                      "--target", self._target, "--title", tag, "--notes", "")

    def upload_asset(self, tag: str, path: Path) -> None:
        self._release("upload", tag, str(path), "-R", self._repo)
