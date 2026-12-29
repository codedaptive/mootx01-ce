#!/usr/bin/env python3
import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from encoder_manifest.gh_cli_release import GhCliRelease
from encoder_manifest.manifest_error import ManifestError
from encoder_manifest.publish_release_assets import publish_release_assets
from encoder_manifest.release_asset_plan import release_asset_plan


def main() -> int:
    parser = argparse.ArgumentParser(description="Publish extractor release assets without replacing existing files.")
    parser.add_argument("--lines", required=True, type=Path, metavar="FILE")
    parser.add_argument("--dir", required=True, type=Path)
    parser.add_argument("--repo", required=True, metavar="OWNER/REPO")
    parser.add_argument("--target", default="develop/1.1.x", metavar="BRANCH")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    try:
        rows = json.loads(args.lines.read_text(encoding="utf-8"))["packages"]
        plan = release_asset_plan(rows, args.repo)
        gh = GhCliRelease(args.repo, args.target)
        publish_release_assets(plan, args.dir, gh, args.dry_run, emit=lambda line: print(line, flush=True))
    except (ManifestError, OSError, json.JSONDecodeError, KeyError) as error:
        print(f"publish-release-assets: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
