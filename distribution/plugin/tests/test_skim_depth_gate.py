# Small-files: one behaviour checked over every shipped skill copy; its copy extractors serve only this test.
"""Every packaged skill copy must document depth:"skim" on moot_memory_get.

Run from the repository root with:
    make test-one DIR=distribution/plugin
"""
import json
import os
import unittest

from catalog_support import _INSTALL_BUNDLE_V2, _REPO_ROOT, _SKILL_MD


class TestSkimDepthGate(unittest.TestCase):
    """The packaged skill must document depth:"skim" on moot_memory_get.

    All shipped copies are checked:
    - distribution/plugin/skills/mootx01-memory/SKILL.md (the installed plugin skill)
    - apps/mootx01/rust/src/embedded/install-bundle-v2.json: the bundle's
      skillMarkdown, every skillMarkdownByHost entry, and every packaged
      packages/*/mootx01-memory/SKILL.md entry (derived from the bundle's
      own structure, so new hosts are automatically included)
    - apps/mootx01/Sources/MootInstallerCore/Generated/EmbeddedArtifactsV2.swift
      (the copy the macOS installer writes, checked independently because a
      partial regen can update the JSON without updating the Swift copy)

    The assertion is structural: 'skim' must appear in the same paragraph as
    'moot_memory_get'. A bare substring match would pass on any stray occurrence
    and is not sufficient. The paragraph must also name the two contract flags,
    'complete' and 'budgetHonored', that describe the skim response shape.

    To repair: edit the teaching source at
    apps/moot-agent-skills/shared/aria-v2/HOW_TO_USE_MOOTX01.md, then
    regenerate all files with the maintainer packager (make packager-regen) and
    commit the result.

    TEST_SKILL_MD_PATH, TEST_INSTALL_BUNDLE_PATH, and TEST_SWIFT_EMBED_PATH
    redirect the inputs to arbitrary paths so this gate can be proved red
    against base copies (via `git show <sha>:<path>`) without mutating the
    working tree. Do not remove them.
    """

    _SWIFT_EMBED = os.path.join(
        _REPO_ROOT,
        "apps", "mootx01", "Sources", "MootInstallerCore", "Generated",
        "EmbeddedArtifactsV2.swift",
    )

    @staticmethod
    def _extract_swift_bundle_skill(swift_path):
        """Return the skillMarkdown string embedded in EmbeddedArtifactsV2.swift.

        The Swift file stores the install bundle as a single-line string literal
        assigned to `installBundleJSON`. The JSON content is encoded using
        standard C/JSON escape sequences (backslash-quote for double-quote,
        backslash-backslash for a literal backslash, backslash-n for newline).
        Decoding is done in two passes: wrap the raw string body in quotes and
        use json.loads to unescape one layer of string encoding, then json.loads
        a second time to parse the JSON object.
        """
        with open(swift_path, encoding="utf-8") as f:
            for line in f:
                if "installBundleJSON" in line and "public static let" in line:
                    eq = line.index("=")
                    start = line.index('"', eq) + 1
                    end = line.rindex('"')
                    raw = line[start:end]
                    # One layer of Swift/JSON string unescaping, then parse object.
                    inner = json.loads('"' + raw + '"')
                    bundle = json.loads(inner)
                    return bundle.get("skillMarkdown", "")
        return ""

    @staticmethod
    def _enumerate_bundle_copies(bundle):
        """Return (label, text) pairs for every skill-text copy inside the bundle.

        Enumerates:
        - skillMarkdown (the canonical copy)
        - every value under skillMarkdownByHost (per-host compiled copies)
        - every packages entry whose key ends with
          'mootx01-memory/SKILL.md' (per-host packaged files)

        The set is derived from the bundle's own structure so new hosts are
        automatically included when the packager adds them.
        """
        copies = []
        sm = bundle.get("skillMarkdown", "")
        copies.append(("install-bundle-v2.json:skillMarkdown", sm))
        for host, text in bundle.get("skillMarkdownByHost", {}).items():
            copies.append(
                (f"install-bundle-v2.json:skillMarkdownByHost/{host}", text)
            )
        for key, text in bundle.get("packages", {}).items():
            if key.endswith("mootx01-memory/SKILL.md") and isinstance(text, str):
                copies.append((f"install-bundle-v2.json:packages/{key}", text))
        return copies

    def test_packaged_skill_documents_skim_depth_on_memory_get(self):
        """All packaged skill copies must contain a paragraph naming skim,
        moot_memory_get, complete, and budgetHonored in the same paragraph."""
        skill_md_path = os.environ.get("TEST_SKILL_MD_PATH", _SKILL_MD)
        with open(skill_md_path, encoding="utf-8") as f:
            skill_text = f.read()

        install_bundle_path = os.environ.get(
            "TEST_INSTALL_BUNDLE_PATH", _INSTALL_BUNDLE_V2
        )
        with open(install_bundle_path, encoding="utf-8") as f:
            bundle = json.load(f)

        # Derive every skill-text copy from the bundle structure, not a
        # hardcoded count, so a new host added to the packager is automatically
        # included.
        bundle_copies = self._enumerate_bundle_copies(bundle)
        # The expected count is 1 (skillMarkdown) + N (skillMarkdownByHost) + N
        # (packages/*/mootx01-memory/SKILL.md), where N is the number of hosts.
        # The packages entries are one-to-one with skillMarkdownByHost, so the
        # total is always 2*N+1. A missing key or wrong-type value signals a
        # packager regression — a host shipping no skill text is a worse defect
        # than a host shipping stale text.
        n_hosts = len(bundle.get("skillMarkdownByHost", {}))
        self.assertGreater(
            n_hosts, 0,
            "install-bundle-v2.json:skillMarkdownByHost is empty — the packager "
            "emitted no per-host skill copies.",
        )
        expected_copies = 2 * n_hosts + 1
        self.assertEqual(
            len(bundle_copies), expected_copies,
            f"Expected {expected_copies} skill-text copies from the install bundle "
            f"(1 skillMarkdown + {n_hosts} skillMarkdownByHost + {n_hosts} packages "
            f"entries), got {len(bundle_copies)}. "
            f"A host with missing or wrong-type text means a host is shipping no "
            f"skill text — inspect install-bundle-v2.json:skillMarkdownByHost and "
            f":packages and update _enumerate_bundle_copies to match.",
        )
        for label, text in bundle_copies:
            self.assertNotEqual(
                text, "",
                f"install-bundle-v2.json: copy '{label}' is empty — "
                f"this host is shipping no skill text.",
            )

        # The Swift installer artifact embeds the same bundle and is checked
        # independently: a partial regen can update the JSON without updating
        # the Swift copy.
        swift_embed_path = os.environ.get("TEST_SWIFT_EMBED_PATH", self._SWIFT_EMBED)
        swift_skill_text = self._extract_swift_bundle_skill(swift_embed_path)
        self.assertNotEqual(
            swift_skill_text, "",
            f"Could not extract skillMarkdown from {swift_embed_path}. "
            f"Check that the file contains a 'public static let installBundleJSON' "
            f"assignment with the bundle JSON as a single-line string literal.",
        )

        copies = [
            ("distribution/plugin/skills/mootx01-memory/SKILL.md", skill_text),
        ]
        copies.extend(bundle_copies)
        copies.append((
            "apps/mootx01/Sources/MootInstallerCore/Generated/"
            "EmbeddedArtifactsV2.swift:skillMarkdown",
            swift_skill_text,
        ))

        for label, text in copies:
            paragraphs = [p for p in text.split("\n\n") if p.strip()]
            matching = [
                p for p in paragraphs
                if "moot_memory_get" in p and "skim" in p
            ]
            self.assertTrue(
                len(matching) >= 1,
                f"{label}: no paragraph contains both 'moot_memory_get' and 'skim'. "
                f"The teaching source at "
                f"apps/moot-agent-skills/shared/aria-v2/HOW_TO_USE_MOOTX01.md must "
                f"document depth:\"skim\" in the moot_memory_get section; "
                f"regenerate with the maintainer packager (make packager-regen).",
            )
            para = matching[0]
            for token in ("complete", "budgetHonored"):
                self.assertIn(
                    token, para,
                    f"{label}: the paragraph containing 'moot_memory_get' and 'skim' "
                    f"does not mention '{token}'. "
                    f"Edit apps/moot-agent-skills/shared/aria-v2/HOW_TO_USE_MOOTX01.md "
                    f"and regenerate with the maintainer packager (make packager-regen).",
                )


if __name__ == "__main__":
    unittest.main()
