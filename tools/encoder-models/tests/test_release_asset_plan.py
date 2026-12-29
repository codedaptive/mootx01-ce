from support import OTHER_SHA, REPO, SHA, row

import pytest

from encoder_manifest.manifest_error import ManifestError
from encoder_manifest.planned_asset import PlannedAsset
from encoder_manifest.release_asset_plan import ASSET_SIZE_CAP, release_asset_plan


@pytest.mark.parametrize("case", [
    "pairs", "cap", "wrong_tag", "wrong_repo", "bad_id", "different_sha",
    "different_size", "different_tag_same_asset", "over_cap", "bad_sha",
    "uppercase_sha", "bool_size", "zero_size",
])
def test_release_asset_plan(case):
    rows = [
        row("base-e-v49-coreai", "base-e-v49-coreai.tar.gz", "models-base-e-v49"),
        row("base-e-v49-onnx", "base-e-v49-onnx.tar.gz", "models-base-e-v49", OTHER_SHA, 7),
        row("lora-e-v59-coreai", "lora-e-v59.tar.gz", "models-lora-e-v59", OTHER_SHA, 7),
        row("lora-e-v59-onnx", "lora-e-v59.tar.gz", "models-lora-e-v59", OTHER_SHA, 7),
    ]
    if case == "pairs":
        assert release_asset_plan(rows, REPO) == [
            PlannedAsset("models-base-e-v49", "base-e-v49-coreai.tar.gz", SHA, 3),
            PlannedAsset("models-base-e-v49", "base-e-v49-onnx.tar.gz", OTHER_SHA, 7),
            PlannedAsset("models-lora-e-v59", "lora-e-v59.tar.gz", OTHER_SHA, 7),
        ]
        return
    if case == "cap":
        rows[0]["size_bytes"] = 2147483648
        assert ASSET_SIZE_CAP == 2147483648
        assert release_asset_plan(rows[:1], REPO) == [
            PlannedAsset("models-base-e-v49", "base-e-v49-coreai.tar.gz", SHA, 2147483648),
        ]
        return
    if case == "wrong_tag":
        rows[0]["expected_url"] = "https://github.com/codedaptive/mootx01-ee/releases/download/wrong/base-e-v49-coreai.tar.gz"
    elif case == "wrong_repo":
        rows[0]["expected_url"] = "https://github.com/other/repo/releases/download/models-base-e-v49/base-e-v49-coreai.tar.gz"
    elif case == "bad_id":
        rows[0]["id"] = "base-e-v49"
    elif case == "different_sha":
        rows[3]["sha256"] = SHA
    elif case == "different_size":
        rows[3]["size_bytes"] = 8
    elif case == "different_tag_same_asset":
        rows.append(row("other-onnx", "lora-e-v59.tar.gz", "models-other", OTHER_SHA, 7))
    elif case == "over_cap":
        rows[0]["size_bytes"] = 2147483649
    elif case == "bad_sha":
        rows[0]["sha256"] = "not-a-sha256"
    elif case == "uppercase_sha":
        rows[0]["sha256"] = "A" * 64
    elif case == "bool_size":
        rows[0]["size_bytes"] = True
    elif case == "zero_size":
        rows[0]["size_bytes"] = 0
    with pytest.raises(ManifestError):
        release_asset_plan(rows, REPO)
