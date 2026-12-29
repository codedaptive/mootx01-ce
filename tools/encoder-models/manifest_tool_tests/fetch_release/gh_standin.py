GH_PROGRAM = r'''
import json, os, sys
from pathlib import Path

args = sys.argv[1:]
if args[:2] == ["auth", "token"]:
    mode = os.environ["FETCH_GH_AUTH"]
    if mode in ("in", "failing"):
        print(os.environ.get("GH_TOKEN") or "gho_standinLOGIN_9c1e")
    sys.exit(0 if mode in ("in", "empty") else "no oauth token found for github.com")
Path(os.environ["FETCH_GH_LOG"]).write_text(json.dumps(args))
Path(args[args.index("-O") + 1]).write_bytes(Path(os.environ["FETCH_ASSET"]).read_bytes())
'''
