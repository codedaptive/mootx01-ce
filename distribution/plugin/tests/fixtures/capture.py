#!/usr/bin/env python3
"""Recapture this directory's catalog fixtures from one debug binary.

Usage: capture.py BIN PORT OUTDIR SCRATCH
  BIN      the mootx01 debug binary (Swift or Rust)
  PORT     swift | rust: names the files <PORT>_tools_list.json and
           <PORT>_moot_help.json
  OUTDIR   where the two files are written (this directory)
  SCRATCH  a scratch directory: the serve opens a fresh database at
           SCRATCH/capture and runs with HOME (and CFFIXED_USER_HOME, which
           Foundation reads instead of HOME) at SCRATCH/home, so a capture
           never opens the user's estate or reads ~/.mootx01.

The serve runs with a clean environment: PATH, the scratch HOME, and the
catalog switches pinned to the committed fixtures' configuration
(MOOTX01_VAULT=1, MOOTX01_MEMORY_TOOL=0), so an operator's own MOOTX01_*
settings never reach the capture. A serve that does not answer within
CAPTURE_TIMEOUT seconds is killed and the capture fails.

Run through `make plugin-fixtures-capture`, which builds both debug binaries
first and runs this once per port. The serve speaks newline-delimited
JSON-RPC over stdio: initialize, tools/list and a moot_help call; the tool
list is sorted by name so the file diffs cleanly.
"""
import json
import os
import signal
import subprocess
import sys

CAPTURE_TIMEOUT = 120  # seconds for the whole exchange; a debug serve answers in a few


def main() -> None:
    if len(sys.argv) != 5 or sys.argv[2] not in ("swift", "rust"):
        raise SystemExit(__doc__)
    binary, port, outdir, scratch = sys.argv[1:5]
    home = os.path.join(scratch, "home")
    os.makedirs(home, exist_ok=True)
    env = {
        "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
        "HOME": home,
        "CFFIXED_USER_HOME": home,
        "MOOTX01_VAULT": "1",
        "MOOTX01_MEMORY_TOOL": "0",
    }
    server = subprocess.Popen(
        [binary, "serve", "--db", os.path.join(scratch, "capture")],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
        text=True, env=env)

    def send(message: dict) -> None:
        server.stdin.write(json.dumps(message) + "\n")
        server.stdin.flush()

    def receive(request_id: int) -> dict:
        # Skip log lines and notifications until the response with this id.
        while True:
            line = server.stdout.readline()
            if not line:
                raise SystemExit(f"{port}: server closed before answering request {request_id}")
            try:
                message = json.loads(line)
            except ValueError:
                continue
            if message.get("id") == request_id:
                return message

    def timed_out(_signum, _frame):
        raise SystemExit(f"{port}: no answer within {CAPTURE_TIMEOUT}s")

    signal.signal(signal.SIGALRM, timed_out)
    signal.alarm(CAPTURE_TIMEOUT)
    try:
        send({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2024-11-05", "capabilities": {},
            "clientInfo": {"name": "fixture-capture", "version": "1"}}})
        initialized = receive(1)
        send({"jsonrpc": "2.0", "method": "notifications/initialized"})
        send({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}})
        tool_list = receive(2)
        send({"jsonrpc": "2.0", "id": 3, "method": "tools/call",
              "params": {"name": "moot_help", "arguments": {}}})
        help_response = receive(3)
    finally:
        signal.alarm(0)
        server.stdin.close()
        server.terminate()
        try:
            server.wait(timeout=10)
        except subprocess.TimeoutExpired:
            server.kill()
            server.wait()

    tools = sorted(tool_list["result"]["tools"], key=lambda tool: tool["name"])
    listing = {
        "binary": f"{port} port, debug build",
        "count": len(tools),
        "names": [tool["name"] for tool in tools],
        "server": initialized["result"]["serverInfo"],
        "tools": tools,
    }
    for name, payload in ((f"{port}_tools_list.json", listing), (f"{port}_moot_help.json", help_response)):
        with open(os.path.join(outdir, name), "w") as handle:
            json.dump(payload, handle, indent=2, sort_keys=True)
    print(port, len(tools))


if __name__ == "__main__":
    main()
