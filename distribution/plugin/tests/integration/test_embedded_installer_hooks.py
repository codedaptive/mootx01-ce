"""Join canonical hook payloads with both committed installer bundles.

Read generated artifacts as data; do not build the packager, import the hooks,
or run an installer. A missed regeneration must fail this integration check.
"""

import hashlib
import json
from pathlib import Path
import unittest


_REPO = Path(__file__).resolve().parents[4]
_CANONICAL = _REPO / "tools/moot-packager/Data/canonical/hooks"
_SWIFT_BUNDLE = (
    _REPO / "apps/mootx01/Sources/MootInstallerCore/Generated/EmbeddedArtifactsV2.swift"
)
_RUST_BUNDLE = _REPO / "apps/mootx01/rust/src/embedded/install-bundle-v2.json"

# Installer destinations and their canonical payloads are the packaging contract,
# not expectations obtained by running the generator under test.
_HOOK_PAYLOADS = {
    "claude-code/hooks/hooks.json": "hooks-wiring-claude.json",
    "claude-code/hooks/moot_hooks.py": "moot_hooks.py",
    "claude-code/hooks/moot_update_check.py": "moot_update_check.py",
    "codex/.codex/hooks.json": "hooks-wiring-codex.json",
}


def _swift_bundle():
    # embed-bundle.py emits compact JSON inside one escaped string literal.
    # Decode that data envelope without compiling or evaluating Swift source.
    prefix = "public static let installBundleJSON = "
    literals = [
        line.strip()[len(prefix):]
        for line in _SWIFT_BUNDLE.read_text(encoding="utf-8").splitlines()
        if line.strip().startswith(prefix)
    ]
    if len(literals) != 1:
        raise ValueError("Expected exactly one generated Swift install bundle")
    return json.loads(json.loads(literals[0]))


class TestEmbeddedInstallerHooks(unittest.TestCase):
    def assert_hooks_match_canonical(self, bundle, port):
        packages = bundle["packages"]
        for destination, canonical_name in _HOOK_PAYLOADS.items():
            with self.subTest(port=port, destination=destination):
                self.assertIn(destination, packages)
                actual = packages[destination].encode("utf-8")
                expected = (_CANONICAL / canonical_name).read_bytes()
                self.assertEqual(
                    hashlib.sha256(actual).hexdigest(),
                    hashlib.sha256(expected).hexdigest(),
                    f"{port} installer hook {destination} differs from canonical "
                    f"{canonical_name}; regenerate with make packager-regen",
                )

    def test_swift_installer_hooks_match_canonical(self):
        self.assert_hooks_match_canonical(_swift_bundle(), "Swift")

    def test_rust_installer_hooks_match_canonical(self):
        bundle = json.loads(_RUST_BUNDLE.read_bytes())
        self.assert_hooks_match_canonical(bundle, "Rust")
