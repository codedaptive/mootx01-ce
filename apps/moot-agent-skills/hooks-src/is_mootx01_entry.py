import os

from session_messages import DAEMON_URLS


def is_mootx01_entry(entry):
    """True when an mcpServers entry is this estate's MOOTx01 server.

    Mirrors the installer's ownership check (MCPEntryOwnership.swift). A string
    `url` decides the entry alone: it must be one of DAEMON_URLS. Without a
    string url, the entry must be a stdio command whose basename is `mootx01`
    and whose args include `serve` or `proxy`. Args containing `--db` or
    `--db=...` select another estate, so the entry is not this estate's,
    whatever its shape. Malformed entries are not ours.
    """
    if not isinstance(entry, dict):
        return False
    args = entry.get("args")
    if not isinstance(args, list) or not all(isinstance(a, str) for a in args):
        args = []
    if any(a == "--db" or a.startswith("--db=") for a in args):
        return False
    url = entry.get("url")
    if isinstance(url, str):
        return url in DAEMON_URLS
    command = entry.get("command")
    if not isinstance(command, str):
        return False
    # rstrip mirrors URL.lastPathComponent, which ignores a trailing slash.
    base = os.path.basename(command.rstrip("/"))
    return base == "mootx01" and ("serve" in args or "proxy" in args)
