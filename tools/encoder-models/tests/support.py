import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from encoder_manifest.manifest_error import ManifestError


REPO = "codedaptive/mootx01-ee"
SHA = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
OTHER_SHA = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"


def row(id, archive, tag, sha=SHA, size=3):
    return {
        "id": id, "archive": archive, "sha256": sha, "size_bytes": size,
        "expected_url": f"https://github.com/{REPO}/releases/download/{tag}/{archive}",
    }


class ReleaseStandIn:
    def __init__(self, releases, fail_upload=None):
        self.releases = releases
        self.fail_upload = fail_upload
        self.calls = []

    def release_assets(self, tag):
        return self.releases.get(tag)

    def create_release(self, tag):
        self.calls.append(("create", tag))

    def upload_asset(self, tag, path):
        self.calls.append(("upload", tag, path))
        if path.name == self.fail_upload:
            raise ManifestError(f"upload failed: {path.name}")
