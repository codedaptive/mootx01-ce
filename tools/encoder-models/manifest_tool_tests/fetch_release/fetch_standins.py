"""Offline HTTP and gh command stand-ins and release fixtures for fetch-release tests."""

import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

from manifest_tool_tests.fetch_release.gh_standin import GH_PROGRAM

ROOT = Path(__file__).resolve().parents[2]
REPO = "example-owner/example-models"
TOKEN = "ghs_standinTOKEN_4f2a"
LOCATION = "https://downloads.example.test/model.tar.gz"
ASSET_BYTES = b"asset from redirect\n"
ASSET_SHA = "0be7a894fd67360e1ab9cf93d519f75bad2b8df1f65f06b72bc5caf3d0b538b7"

PROGRAM = r'''
import json, os, sys
from pathlib import Path

args = sys.argv[1:]
tool = Path(sys.argv[0]).name
REASONS = {401: "Unauthorized", 404: "Not Found"}
headers = {}
mode = None
rc = os.environ.get("WGETRC")
if rc:
    p = Path(rc)
    mode = p.stat().st_mode & 0o777
    for line in p.read_text().splitlines():
        key, value = line.split("=", 1)
        if key.strip().lower() == "header":
            name, value = value.strip().split(":", 1)
            headers[name.lower()] = value.strip()
url = next(a for a in args if a.startswith("https://"))
out = args[args.index("-o") + 1] if "-o" in args else args[args.index("-O") + 1] if "-O" in args else args[args.index("-qO") + 1]
for i, arg in enumerate(args):
    if arg == "-H":
        value = args[i + 1]
        if value.startswith("@"):
            if tool == "curl" and args[0] != "-q":
                sys.exit(2)
            p = Path(value[1:])
            mode = p.stat().st_mode & 0o777
            value = p.read_text().strip()
        name, value = value.split(":", 1)
        headers[name.lower()] = value.strip()
    elif arg.startswith("--header="):
        name, value = arg.split("=", 1)[1].split(":", 1)
        headers[name.lower()] = value.strip()
with open(os.environ["FETCH_LOG"], "a") as log:
    log.write(json.dumps({"argv": args, "url": url, "headers": headers, "mode": mode}) + "\n")
routes = json.loads(Path(os.environ["FETCH_ROUTES"]).read_text())
route = routes.get(url, {"status": 404})
status = route.get("status", 200)
write_out = args[args.index("-w") + 1] if "-w" in args else ""
if status >= 400:
    if tool == "curl" and "%{http_code}" in write_out:
        print(status, end="")
    if tool == "wget" and "-S" in args:
        print(f"  HTTP/1.1 {status} {REASONS.get(status, 'Error')}", file=sys.stderr)
    sys.exit(22 if tool == "curl" else 8)
if route.get("location"):
    if tool == "curl" and "-L" not in "".join(args):
        Path(out).write_bytes(Path(route["body"]).read_bytes())
        if "-w" in args:
            print(route["location"], end="")
        sys.exit(0)
    if tool == "wget" and "--max-redirect=0" in args:
        Path(out).write_bytes(Path(route["body"]).read_bytes())
        print("  HTTP/1.1 302 Found\n  Location: " + route["location"], file=sys.stderr)
        sys.exit(8)
    url = route["location"]
    with open(os.environ["FETCH_LOG"], "a") as log:
        log.write(json.dumps({"argv": args, "url": url, "headers": headers, "mode": mode}) + "\n")
    route = routes[url]
Path(out).write_bytes(Path(route["body"]).read_bytes())
if "%{http_code}" in write_out:
    print(200, end="")
'''


def fetch_fixture(root: Path, tool: str, token: bool, release: str, gh: str = ""):
    """Run the real fetch command with a private PATH and configured routes."""
    tag, asset, _ = subprocess.check_output(
        [sys.executable, str(ROOT / "required_models.py"), "pins", "minilm-l6-v2-w60", "linux"],
        text=True,
    ).split()
    bin_dir = root / "bin"
    bin_dir.mkdir()
    for name in ("bash", "env", "python3", "dirname", "awk", "shasum", "sha256sum",
                 "mktemp", "rm", "cat", "mkdir", "mv", "cp", "tar", "head", "tr", "printf", "chmod"):
        path = shutil.which(name)
        if path:
            (bin_dir / name).symlink_to(path)
    for name in ("gh", "curl", "wget") if tool == "gh" else ("gh", tool) if gh else (tool,):
        program = bin_dir / name
        program.write_text(f"#!{sys.executable}\n" + (GH_PROGRAM if name == "gh" else PROGRAM))
        program.chmod(0o755)
    api = f"https://api.github.com/repos/{REPO}/releases"
    browser = f"https://github.com/{REPO}/releases/download/{tag}/{asset}"
    json_body = root / "release.json"
    json_body.write_text(json.dumps({"assets": [
        {"name": asset + ".extra", "id": 123},
        *([{"name": asset, "id": 456}] if release in ("found", "redirect") else []),
        {"name": "other.tar.gz", "id": 789},
    ]}))
    redirect_body = root / "redirect-body"
    redirect_body.write_bytes(b"not the asset\n")
    asset_body = root / "asset-body"
    asset_body.write_bytes(ASSET_BYTES)
    routes = {
        f"{api}/tags/{tag}": {"body": str(json_body), "status": 404 if release == "404" else 200},
        f"{api}/assets/456": {"body": str(redirect_body), "location": LOCATION},
        LOCATION: {"body": str(asset_body)},
        browser: {"body": str(asset_body),
                  "status": int(release.split("-")[1]) if release.startswith("browser-") else 200},
    }
    if release == "redirect":
        target = f"https://moved.example.test/repos/{REPO}/releases/tags/{tag}"
        routes[f"{api}/tags/{tag}"] = {"body": str(redirect_body), "location": target}
        routes[target] = {"body": str(json_body)}
    route_file = root / "routes.json"
    route_file.write_text(json.dumps(routes))
    log = root / "requests.jsonl"
    env = os.environ.copy()
    for key in ("GITHUB_REPOSITORY", "GH_TOKEN", "PYTHON_BIN", "WGETRC"):
        env.pop(key, None)
    env.update(PATH=str(bin_dir), MOOTX01_REPO=REPO, FETCH_NOCACHE="1",
               FETCH_LOG=str(log), FETCH_ROUTES=str(route_file), PYTHON_BIN=sys.executable,
               FETCH_GH_LOG=str(root / "gh-argv.json"), FETCH_ASSET=str(asset_body),
               FETCH_GH_AUTH="in" if tool == "gh" else gh)
    if token:
        env["GH_TOKEN"] = TOKEN
    result = subprocess.run([str(bin_dir / "bash"), str(ROOT / "fetch-release.sh"),
                             "onnx", str(root / "dest"), "minilm-l6-v2-w60"],
                            env=env, capture_output=True, text=True)
    requests = [json.loads(line) for line in log.read_text().splitlines()] if log.exists() else []
    return tag, asset, result, requests
