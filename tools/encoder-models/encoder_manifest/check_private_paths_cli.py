from __future__ import annotations

from pathlib import Path

from .check_private_paths import check_private_paths


def check_private_paths_cli(paths: list[Path]) -> int:
    findings = {path: check_private_paths(path) for path in paths}
    for path in paths:
        for finding in findings[path]:
            print(f"{path}: {finding}")
    for path in paths:
        if not findings[path]:
            print(f"clean: {path}")
    return 1 if any(findings.values()) else 0
