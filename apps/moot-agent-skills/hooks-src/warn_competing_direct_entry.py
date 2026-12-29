import json
import os

from is_mootx01_entry import is_mootx01_entry
from session_messages import COMPETING_ENTRY_MESSAGE


def warn_competing_direct_entry():
    """Warn, but never edit, when ~/.claude.json holds a MOOTx01 server entry
    under a key other than `mootx01`. The direct installer registers under
    `mootx01` in this file; the plugin registers `memory` inside the plugin,
    not here, so this check never sees it. An entry under another key that
    reaches the same estate may open a second connection. One line is printed
    per such entry. Entries for another estate (`--db`) and entries for
    unrelated servers are not reported (see is_mootx01_entry).
    Read-only: this function never writes the config file.
    Every failure path is silent: a broken hook must never break a session.
    """
    path = os.path.expanduser("~/.claude.json")
    try:
        with open(path, "r", encoding="utf-8") as fh:
            config = json.load(fh)
    except Exception:
        return
    if not isinstance(config, dict):
        return
    servers = config.get("mcpServers")
    if not isinstance(servers, dict):
        return
    for key, entry in servers.items():
        if key == "mootx01" or not is_mootx01_entry(entry):
            continue
        print(COMPETING_ENTRY_MESSAGE.format(name=key, path=path))
