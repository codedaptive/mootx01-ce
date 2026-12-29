from support import REPO

from types import SimpleNamespace

import pytest

from encoder_manifest.gh_cli_release import GhCliRelease
from encoder_manifest.manifest_error import ManifestError


@pytest.mark.parametrize("returncode,stdout,stderr,expected", [
    (0, '{"assets":[{"name":"A","size":3,"digest":"sha256:abc"}]}', "", [{"name": "A", "size": 3, "digest": "sha256:abc"}]),
    (1, "", "release not found", None),
    (1, "", "permission denied", ManifestError),
])
def test_release_assets(returncode, stdout, stderr, expected):
    calls = []

    def run(argv, **kwargs):
        calls.append((argv, kwargs))
        return SimpleNamespace(returncode=returncode, stdout=stdout, stderr=stderr)

    gh = GhCliRelease(REPO, "develop/1.1.x", run=run)
    if expected is ManifestError:
        with pytest.raises(ManifestError, match="permission denied"):
            gh.release_assets("T")
    else:
        assert gh.release_assets("T") == expected
    assert calls == [
        (["gh", "release", "view", "T", "-R", "codedaptive/mootx01-ee", "--json", "assets"],
         {"capture_output": True, "text": True, "check": False}),
    ]


@pytest.mark.parametrize("returncode", [0, 1], ids=["success", "failure"])
def test_create_release(returncode):
    calls = []

    def run(argv, **kwargs):
        calls.append((argv, kwargs))
        return SimpleNamespace(returncode=returncode, stdout="", stderr="failure")

    gh = GhCliRelease(REPO, "develop/1.1.x", run=run)
    if returncode:
        with pytest.raises(ManifestError):
            gh.create_release("T")
    else:
        gh.create_release("T")
    assert calls == [
        (["gh", "release", "create", "T", "-R", "codedaptive/mootx01-ee", "--prerelease",
          "--latest=false", "--target", "develop/1.1.x", "--title", "T", "--notes", ""],
         {"capture_output": True, "text": True, "check": False}),
    ]


@pytest.mark.parametrize("returncode", [0, 1], ids=["success", "failure"])
def test_upload_asset(tmp_path, returncode):
    calls = []

    def run(argv, **kwargs):
        calls.append((argv, kwargs))
        return SimpleNamespace(returncode=returncode, stdout="", stderr="failure")

    path = tmp_path / "A"
    gh = GhCliRelease(REPO, "develop/1.1.x", run=run)
    if returncode:
        with pytest.raises(ManifestError):
            gh.upload_asset("T", path)
    else:
        gh.upload_asset("T", path)
    assert calls == [
        (["gh", "release", "upload", "T", str(path), "-R", "codedaptive/mootx01-ee"],
         {"capture_output": True, "text": True, "check": False}),
    ]
    assert "--clobber" not in calls[0][0]
