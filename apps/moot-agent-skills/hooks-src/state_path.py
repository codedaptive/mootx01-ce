import os


def _hooks_state_dir():
    """Return a per-user private directory for hook state files, creating it
    if absent.

    Follows the same pattern as _user_cache_dir (the update-check hook's
    cache-dir helper): XDG_CACHE_HOME or
    ~/.cache, subdirectory mootx01/hooks. The directory is created with
    mode 0o700 to restrict access to session state files; an existing
    directory keeps its permissions.
    """
    # SECURITY: per-user directory, not shared /tmp — shared /tmp lets another
    # local user pre-create the file or read plan metadata written by this user.
    xdg = os.environ.get("XDG_CACHE_HOME")
    if xdg:
        base = os.path.join(xdg, "mootx01", "hooks")
    else:
        base = os.path.join(os.path.expanduser("~"), ".cache", "mootx01", "hooks")
    os.makedirs(base, mode=0o700, exist_ok=True)
    return base


def state_path(session_id):
    """Return the absolute path of the state file for `session_id`."""
    # Only alphanumeric characters, `-` and `_` are kept, so a session id cannot
    # put a path separator into the file name. The cost: ids that differ only in
    # the stripped characters share one state file. That is acceptable because
    # the session ids this hook receives are UUIDs, which contain nothing that
    # is stripped.
    safe = "".join(c for c in str(session_id) if c.isalnum() or c in "-_")
    return os.path.join(_hooks_state_dir(), "mootx01-hooks-%s.json" % (safe or "default"))
