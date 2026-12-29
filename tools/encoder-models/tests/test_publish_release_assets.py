from support import OTHER_SHA, SHA, ReleaseStandIn

import re
from contextlib import nullcontext

import pytest

from encoder_manifest.manifest_error import ManifestError
from encoder_manifest.planned_asset import PlannedAsset
from encoder_manifest.publish_release_assets import publish_release_assets


@pytest.mark.parametrize("case,releases,error,expected_lines", [
    ("missing_release", {}, None, ["create T", "upload T A"]),
    ("two_assets", {}, None, ["create T", "upload T A", "upload T B"]),
    ("dry_run", {}, None, ["dry-run: create T", "dry-run: upload T A"]),
    ("keep", {"T": [{"name": "A", "size": 3, "digest": "sha256:" + SHA}]}, None, ["keep T A"]),
    ("missing_asset", {"T": []}, None, ["upload T A"]),
    ("failed_upload", {"T": []}, "upload failed: B", ["upload T A"]),
    ("null_digest", {"U": [{"name": "B", "size": 3, "digest": None}]},
     "U B: release asset has no digest", []),
    ("different_digest", {"U": [{"name": "B", "size": 3, "digest": "sha256:" + OTHER_SHA}]},
     "U B: release asset digest sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
     " differs from sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", []),
    ("different_size", {"U": [{"name": "B", "size": 4, "digest": "sha256:" + SHA}]},
     "U B: release asset size 4 differs from 3", []),
    ("missing_file", {}, "{path}: missing file", []),
    ("wrong_file_size", {}, "{path}: size mismatch", []),
    ("wrong_file_sha", {}, "{path}: sha256 mismatch", []),
])
def test_publish_release_assets(tmp_path, case, releases, error, expected_lines):
    a, b = tmp_path / "A", tmp_path / "B"
    a.write_bytes(b"abc")
    plan = [PlannedAsset("T", "A", SHA, 3)]
    if case in {"two_assets", "failed_upload"}:
        plan.append(PlannedAsset("T", "B", SHA, 3))
    elif error:
        # A needs a new release, so a refusal on B must prevent even the first create.
        plan.append(PlannedAsset("U", "B", SHA, 3))
    if len(plan) == 2 and case != "missing_file":
        b.write_bytes({"wrong_file_size": b"abcd", "wrong_file_sha": b"xyz"}.get(case, b"abc"))

    gh = ReleaseStandIn(releases, fail_upload="B" if case == "failed_upload" else None)
    lines = []
    with pytest.raises(ManifestError, match=f"^{re.escape(error.format(path=b))}$") if error else nullcontext():
        publish_release_assets(plan, tmp_path, gh, case == "dry_run", emit=lines.append)
    assert lines == expected_lines
    assert gh.calls == {
        "missing_release": [("create", "T"), ("upload", "T", a)],
        "two_assets": [("create", "T"), ("upload", "T", a), ("upload", "T", b)],
        "missing_asset": [("upload", "T", a)],
        "failed_upload": [("upload", "T", a), ("upload", "T", b)],
    }.get(case, [])
