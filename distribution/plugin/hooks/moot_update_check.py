#!/usr/bin/env python3
"""MOOTx01 update check for Claude Code (SessionStart).

This is the only hook in this adapter that makes an external network request
(the moot_hooks hook opens only a loopback socket). The request is made only in
fetch_latest_version, so that boundary is easy to audit.

What it does, exactly:
  1. Normally at most once per 24 hours, makes one HTTPS GET to the GitHub
     releases API for codedaptive/mootx01-ce and reads the latest tag. The
     force override bypasses the throttle; cache write failure can also repeat it.
  2. Compares it to the locally installed version (`mootx01 --version`).
  3. If a newer version exists, prints a one-line notice (injected as
     session context), normally once per version. A failed cache write can
     cause the notice to repeat.

What it never does:
  - Intentionally send telemetry or user data. The request sets a User-Agent;
    the network connection also exposes its source address to the endpoint.
  - Download or install a release. It reads release metadata and prints a notice.
  - Report failures: offline, rate-limited, CLI missing, repo private, and
    cache errors produce no error message, and every failure path exits 0
    silently. A cache error need not suppress a notice.

Disable it either way:
  - export MOOTX01_NO_UPDATE_CHECK=1 (any non-empty value)
  - or delete this hook's block from .claude/settings.json

Environment overrides (testing / self-hosted):
  MOOTX01_UPDATE_URL          alternate release-info URL (must return JSON
                              with a "tag_name" field)
  MOOTX01_BIN                 alternate path to the mootx01 binary
  MOOTX01_FORCE_UPDATE_CHECK  any non-empty value bypasses the 24h throttle
"""
# The cache path, load_cache, save_cache and main are defined in this file, not
# in a sibling: the cache path is computed when this file is loaded, so each
# fresh load reads XDG_CACHE_HOME again, and main reads fetch_latest_version
# from this module. hooks-src/moot_update_check.py runs past 150 lines for its
# module docstring, which documents the whole hook; the shipped
# moot_update_check.py, for the sibling modules the packager composes into it.

import json
import os
import sys


# Composed from _user_cache_dir.py.
import os


def _user_cache_dir():
    xdg = os.environ.get("XDG_CACHE_HOME")
    if xdg:
        return os.path.join(xdg, "mootx01")
    return os.path.join(os.path.expanduser("~"), ".cache", "mootx01")


# Composed from update_check_constants.py.
DEFAULT_URL = "https://api.github.com/repos/codedaptive/mootx01-ce/releases/latest"
RELEASES_PAGE = "https://github.com/codedaptive/mootx01-ce/releases"
USER_AGENT = "mootx01-update-check"
THROTTLE_SECONDS = 24 * 60 * 60
TIMEOUT_SECONDS = 3
# Longest release version accepted, counted after one leading "v" is dropped.
# Real versions are far shorter; the cap bounds what can reach the notice.
MAX_VERSION_LENGTH = 64


# Composed from version_re.py.
import re

# Shape of a version. Group 1 is the numeric core ("1", "1.2", "1.2.3").
# Group 2 is an optional prerelease suffix of dot- or hyphen-separated
# alphanumeric runs ("-beta", ".rc.1"). The pattern is used three ways: with
# .search() on `mootx01 --version` output, where the first match is the
# installed version; with .fullmatch() on a release tag, where the whole string
# must conform; and by parse_version().
#
# Group 2 matches empty for a stable release and non-empty for a prerelease.
# That presence is the only thing is_newer() reads: a stable release beats a
# prerelease at the same core. The contents of the suffix are not ordered, so
# "-beta" and "-rc1" compare equal.
#
# [0-9] rather than \d: Python's \d also matches non-ASCII digits, which are
# not version numbers and must not reach the printed notice.
VERSION_RE = re.compile(r"([0-9]+(?:\.[0-9]+)*)((?:[-.][0-9A-Za-z]+)*)")


# Composed from validated_version.py.
def validated_version(raw):
    """Return the accepted version string for raw, or None to discard it.

    The rule: strip surrounding whitespace, drop one leading "v" or "V", then
    accept the rest only if it is at most MAX_VERSION_LENGTH characters and
    fullmatches VERSION_RE. Trailing words, an embedded newline, markup, or an
    over-long string all fail, and the caller then behaves as if there were no
    tag. The length is checked before the regex runs, so the regex never sees a
    long input.

    The return value is the accepted text itself. It is the only form that is
    printed or written to the cache; the raw input is never either.

    Security boundary, in one place: the release response is untrusted, and
    "tag_name" is the only field read from it. Nothing from the response reaches
    stdout except the string this function returns, through the notice in
    main(). A cached "latest_tag" takes the same path, because it is passed
    through here on every read.
    """
    if not isinstance(raw, str):
        return None
    text = raw.strip()
    if text[:1] in ("v", "V"):
        text = text[1:]
    if len(text) > MAX_VERSION_LENGTH:
        return None
    if not VERSION_RE.fullmatch(text):
        return None
    return text


# Composed from fetch_latest_version.py.
import json
import os
import urllib.request



def fetch_latest_version():
    """Fetch the release payload and return its tag_name validated, or None.

    Any failure (network, HTTP error, non-JSON body, a missing or rejected
    tag_name) returns None, which the caller treats as no tag.
    """
    url = os.environ.get("MOOTX01_UPDATE_URL", DEFAULT_URL)
    try:
        request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
        with urllib.request.urlopen(request, timeout=TIMEOUT_SECONDS) as response:
            payload = json.load(response)
        return validated_version(payload.get("tag_name"))
    except Exception:
        return None


# Composed from parse_version.py.
def parse_version(text):
    """Return ((numeric core tuple), is_prerelease) or None."""
    if not text:
        return None
    match = VERSION_RE.search(text.strip())
    if not match:
        return None
    core = tuple(int(part) for part in match.group(1).split("."))
    prerelease = bool(match.group(2))
    return core, prerelease


# Composed from installed_version.py.
import os
import shutil
import subprocess



def installed_version():
    """Return (parsed, display_string) for the local install, or None."""
    binary = os.environ.get("MOOTX01_BIN") or shutil.which("mootx01")
    if not binary:
        return None
    try:
        out = subprocess.run(
            [binary, "--version"],
            capture_output=True,
            text=True,
            timeout=TIMEOUT_SECONDS,
        )
        if out.returncode != 0:
            return None
        raw = (out.stdout or out.stderr or "").strip()
        match = VERSION_RE.search(raw)
        if not match:
            return None
        parsed = parse_version(match.group(0))
        if not parsed:
            return None
        return parsed, match.group(0)
    except Exception:
        return None


# Composed from is_newer.py.
def is_newer(remote, local):
    """True when remote is strictly newer than local (conservative)."""
    rcore, rpre = remote
    lcore, lpre = local
    length = max(len(rcore), len(lcore))
    rcore += (0,) * (length - len(rcore))
    lcore += (0,) * (length - len(lcore))
    if rcore != lcore:
        return rcore > lcore
    # Same numeric core: a stable release is newer than a local prerelease.
    return lpre and not rpre


# Composed from is_recent.py.
import math



def is_recent(checked_at, now):
    """True when the finite age (now - checked_at) is below the throttle
    interval. A future timestamp has a negative age and counts as recent.

    Anything else counts as stale, so the release fetch runs: a non-number
    (string, list, object, null), NaN, Infinity, or an integer too large to
    convert to float. Infinity needs its own check, because now - inf is -inf,
    which a bare `<` comparison reads as fresh. Booleans are rejected explicitly
    because Python treats them as ints.
    """
    if isinstance(checked_at, bool) or not isinstance(checked_at, (int, float)):
        return False
    try:
        age = now - checked_at
    except OverflowError:
        return False
    return math.isfinite(age) and age < THROTTLE_SECONDS


# Per-user cache directory — never the shared /tmp, which is world-writable
# and lets another user pre-create the file to inject text into the model
# context via the cached "latest version" field. The cached value is also
# re-validated on every read (see validated_version).
#
# The directory is created by save_cache(), not here: importing this module
# touches nothing on disk. The mootx01 directory this hook creates is mode
# 0o700, so other local users cannot list or replace the cache file in it.
# A directory that already exists keeps its mode.
_CACHE_DIR = _user_cache_dir()
CACHE_PATH = os.path.join(_CACHE_DIR, "update-check.json")


def load_cache():
    try:
        with open(CACHE_PATH, "r", encoding="utf-8") as fh:
            cache = json.load(fh)
            if isinstance(cache, dict):
                return cache
    except Exception:
        pass
    return {}


def save_cache(cache):
    """Write the cache, creating its directory first. Best effort: failures are dropped.

    Creating the directory here rather than at import means a bad cache home (a
    regular file, a read-only parent) costs only this write, never the hook.
    """
    try:
        os.makedirs(_CACHE_DIR, mode=0o700, exist_ok=True)
        with open(CACHE_PATH, "w", encoding="utf-8") as fh:
            json.dump(cache, fh)
    except Exception:
        pass


def main():
    if os.environ.get("MOOTX01_NO_UPDATE_CHECK"):
        sys.exit(0)

    import time

    now = time.time()
    cache = load_cache()
    force = bool(os.environ.get("MOOTX01_FORCE_UPDATE_CHECK"))

    if not force and is_recent(cache.get("checked_at"), now):
        # Re-validated on every read: the cache file sits in a per-user directory,
        # but its contents are still text that would reach the model context.
        latest = validated_version(cache.get("latest_tag"))
    else:
        latest = fetch_latest_version()
        cache["checked_at"] = now
        if latest:
            cache["latest_tag"] = latest
        save_cache(cache)

    if not latest:
        sys.exit(0)

    local = installed_version()
    remote = parse_version(latest)
    if not local or not remote or not is_newer(remote, local[0]):
        sys.exit(0)

    if cache.get("notified_tag") == latest:
        sys.exit(0)
    cache["notified_tag"] = latest
    save_cache(cache)

    # `mootx01 upgrade` is the primary path (verified download + service
    # restart + plugin/permission convergence); the releases page is kept
    # as the fallback for users who prefer package managers.
    print(
        "[MOOTx01] A newer MOOTx01 release is available: %s (installed: "
        "%s). Briefly mention this to the user once at a natural moment — "
        "do not interrupt the current task. Upgrade with `mootx01 upgrade` "
        "(or see %s)."
        % (latest, local[1], RELEASES_PAGE)
    )
    sys.exit(0)


if __name__ == "__main__":
    # Every failure path exits 0 silently (see the module docstring). This guard
    # makes that hold for anything main() does not handle itself, such as a
    # closed stdout: the exception is dropped, not printed as a traceback.
    try:
        main()
    except Exception:
        sys.exit(0)
