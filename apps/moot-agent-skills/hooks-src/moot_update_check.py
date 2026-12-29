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

# As a hook, sibling imports must not write __pycache__ into the user's project.
if __name__ == "__main__":
    sys.dont_write_bytecode = True
# Siblings are found by this file's own folder, never by the working directory.
_HOOKS_DIR = os.path.dirname(os.path.abspath(__file__))
if _HOOKS_DIR not in sys.path:
    sys.path.insert(0, _HOOKS_DIR)

from _user_cache_dir import _user_cache_dir  # noqa: E402
from fetch_latest_version import fetch_latest_version  # noqa: E402
from installed_version import installed_version  # noqa: E402
from is_newer import is_newer  # noqa: E402
from is_recent import is_recent  # noqa: E402
from parse_version import parse_version  # noqa: E402
from update_check_constants import RELEASES_PAGE  # noqa: E402
from validated_version import validated_version  # noqa: E402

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
