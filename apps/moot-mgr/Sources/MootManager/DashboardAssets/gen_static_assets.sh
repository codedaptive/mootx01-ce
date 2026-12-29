#!/usr/bin/env bash
#
# gen_static_assets.sh — regenerate StaticAssets.swift from the editable
# DashboardAssets/ source files: index.html, app.css, three.min.js,
# OrbitControls.js, the parts of the served app.js, and the atlas.list modules.
#
# The dashboard's HTML/CSS/JS live as readable, diffable source files in this
# directory, but the resident host serves them as in-binary string constants
# (StaticAssets.swift) so the host is a single self-contained binary with no
# filesystem static-root (and therefore no path-traversal surface). This script
# is the one-way sync: edit the asset files, run this, commit both.
#
# The served /app.js is composed: app.parts lists its parts, one path per line
# relative to this directory, and appJS is their bytes joined in list order.
# app.js comes first, so the served file starts with its imports; the modules
# after it are top-level function declarations, which hoisting makes visible to
# app.js's DOMContentLoaded wiring. Every part must end in a newline, or a
# trailing `//` comment would swallow the next part's first line.
#
# atlas.list lists the topology views' ES modules (atlas/ and area/), one path
# per line relative to this directory, by the same rules as app.parts. Each is
# served whole at "/" + its entry (`import` statements resolve against that
# path); nothing else under /atlas/ or /area/ is served. rust/build.rs reads
# both lists by the same rules.
#
# Usage:
#   gen_static_assets.sh              — writes to the default source-tree path
#   gen_static_assets.sh <out_path>   — writes to <out_path> instead (used by
#                                       the CI lint gate to write to a temp file
#                                       for comparison without touching the live
#                                       StaticAssets.swift)
#
# It embeds each asset in a Swift extended-delimiter raw string ( ##"""..."""## )
# so no character in the assets needs escaping. If an asset ever contains the
# closing delimiter sequence, this script aborts (raise the delimiter then).
#
# Over the 150-line limit: the generated file's fixed Swift text is emitted
# whole as the HEADER, LOOKUP and FOOTER heredocs.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"

# Optional output-path override for CI lint gate temp-dir comparisons.
out="${1:-$here/../StaticAssets.swift}"

die() {
  echo "ERROR: $*" >&2
  exit 1
}

# True when the file is non-empty and its last byte is a newline. $(...) strips
# a trailing newline, so a newline-ended file leaves nothing.
ends_in_newline() {
  [ -s "$1" ] && [ -z "$(tail -c 1 "$1")" ]
}

# Read the list file $1 into `listed`, refusing an empty line, an absolute path,
# a '..' component, a missing file, or a file that is empty or does not end in a
# newline. The list itself must end in a newline so the read loop sees its last line.
read_list() {
  local list="$1" entry
  ends_in_newline "$here/$list" || die "$list is missing, empty or does not end in a newline."
  listed=()
  while IFS= read -r entry; do
    case "$entry" in
      "") die "$list has an empty line." ;;
      /*) die "$list names an absolute path: $entry" ;;
    esac
    case "/$entry/" in
      */../*) die "$list names a path with a '..' component: $entry" ;;
    esac
    [ -f "$here/$entry" ] || die "$list names a missing file: $entry"
    ends_in_newline "$here/$entry" || die "$list: $entry does not end in a newline."
    listed+=("$entry")
  done < "$here/$list"
}

read_list app.parts
app_parts=("${listed[@]}")
read_list atlas.list
atlas_modules=("${listed[@]}")

sources=(index.html app.css three.min.js OrbitControls.js app.parts "${app_parts[@]}" atlas.list "${atlas_modules[@]}")

# Fast exit: skip regeneration when the output is already newer than every
# source. Keeps incremental builds fast when DashboardAssets/ is unchanged.
up_to_date() {
  [ -f "$out" ] || return 1
  local f
  for f in "${sources[@]}"; do
    [ "$out" -nt "$here/$f" ] || return 1
  done
}
if up_to_date; then
  echo "StaticAssets.swift is up to date, skipping regeneration"
  exit 0
fi

for f in "${sources[@]}"; do
  if grep -qF '"""##' "$here/$f"; then
    die "$f contains the raw-string close delimiter; raise the delimiter."
  fi
done

# Two-pound delimiter (##"""..."""##) so that \#( in Three.js is treated
# as literal text, not Swift string interpolation (which is \##( at this level).
# Emits one constant whose body is the given files joined in order.
emit_asset() {
  local var="$1" file
  shift
  printf '    static let %s = ##"""\n' "$var"
  for file in "$@"; do
    cat "$here/$file"
  done
  printf '\n"""##\n\n'
}

{
  cat <<'HEADER'
// StaticAssets.swift
//
// GENERATED — do not hand-edit. Regenerate with:
//   apps/moot-mgr/Sources/MootManager/DashboardAssets/gen_static_assets.sh
//
// The moot-mgr read-plane dashboard's HTML/CSS/JS, embedded as in-binary
// constants. The resident host serves these from the loopback HTTP listener
// (HTTPReadAPI) so the host ships as one self-contained binary with NO
// filesystem static-root. Because lookups go through an allow-list (`asset(for:)`:
// the fixed names plus the atlas.list modules) rather than mapping a request path onto
// a directory, there is no path-traversal surface (docs/reference/MOOT_MGR_SPEC.md §13 "HTTP read plane"). The editable source
// of truth is DashboardAssets/{index.html,app.css,three.min.js,
// OrbitControls.js}, app.js composed from the parts that
// DashboardAssets/app.parts lists, joined in list order, and the modules
// that DashboardAssets/atlas.list lists, each served at "/" + its entry.

import Foundation

// MARK: - StaticAssets

/// The embedded dashboard assets and the content-type allow-list used by the
/// loopback HTTP read-API to serve the read-plane web UI.
enum StaticAssets {

    // MARK: Embedded asset bodies (generated)

HEADER

  emit_asset indexHTML index.html
  emit_asset appCSS app.css
  emit_asset appJS "${app_parts[@]}"
  emit_asset threeJS three.min.js
  emit_asset orbitControlsJS OrbitControls.js
  index=0
  for module in "${atlas_modules[@]}"; do
    printf '    /// %s\n' "$module"
    emit_asset "atlasModule$index" "$module"
    index=$((index + 1))
  done

  cat <<'LOOKUP'
    // MARK: Lookup

    /// One served asset: its body text and its HTTP `Content-Type`.
    struct Asset: Sendable {
        let body: String
        let contentType: String
    }

    /// Resolve a request path to an embedded asset, or `nil` for anything not on
    /// the allow-list: the fixed names plus the modules atlas.list names.
    /// There is no directory mapping, so an arbitrary path cannot escape it.
    /// Everything else returns `nil` and the caller answers 404.
    static func asset(for path: String) -> Asset? {
        let bare = path.split(separator: "?").first.map(String.init) ?? path
        switch bare {
        case "/", "/index.html":
            return Asset(body: indexHTML, contentType: "text/html; charset=utf-8")
        case "/app.css":
            return Asset(body: appCSS, contentType: "text/css; charset=utf-8")
        case "/app.js":
            return Asset(body: appJS, contentType: "text/javascript; charset=utf-8")
        case "/three.min.js":
            return Asset(body: threeJS, contentType: "text/javascript; charset=utf-8")
        case "/OrbitControls.js":
            return Asset(body: orbitControlsJS, contentType: "text/javascript; charset=utf-8")
LOOKUP

  # One case per atlas.list module; the raw-string label takes any path text as written.
  index=0
  for module in "${atlas_modules[@]}"; do
    printf '        case #"/%s"#:\n' "$module"
    printf '            return Asset(body: atlasModule%s, contentType: "text/javascript; charset=utf-8")\n' "$index"
    index=$((index + 1))
  done

  cat <<'FOOTER'
        default:
            return nil
        }
    }
}
FOOTER
} > "$out"

echo "wrote $out"
