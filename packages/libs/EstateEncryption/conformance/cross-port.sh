#!/usr/bin/env bash
# cross-port.sh — proves the Swift and Rust ports convert one estate database to
# the same content, and that each port opens the other's output.
#
# Usage: conformance/cross-port.sh [<source.sqlite> ...]
#
# With no arguments two sources are built with sqlite3 from fixtures/encrypted-format,
# and checked in this order:
#
#   encrypted-format  source.sql
#   rowid-gap         source.sql, then rowid-gap.sql (ESTATEENCRYPTION_SPEC § 10.1, R-76)
#
# Every source is converted with the key in fixtures/encrypted-format/key.hex
# (one trailing newline stripped). A source is a plaintext SQLite file holding the
# four gated tables.
#
# The rowid-gap source has keyless, index-less tables whose rowids have a gap.
# sqlcipher_export alone renumbers them; each port's ROWID PASS writes them back
# with the source rowids. Its content check (check 4) is what proves that in both
# ports: an export that renumbers fails it and the run exits 1.
#
# Per source, the checks are, in order:
#
#   1. source counts: sqlite3 reads count(*) of drawers, kg_facts, tunnels and
#      recall_trace in the source. The result is the expected line
#      "drawers=A kg_facts=B tunnels=C recall_trace=D" that every check below
#      compares against.
#   2. convert: the Swift `convert` and the Rust `convert` each exit 0 and print
#      the expected line on stdout.
#   3. cross-open: the Swift `--verify` of the Rust output prints the expected
#      line; the Rust `digest` of the Swift output, with the key, succeeds and
#      its drawers, kg_facts, tunnels and recall_trace rows= counts equal the
#      expected counts.
#   4. content: the full Rust `digest` output of each port's output (with the
#      key) equals the full `digest` output of the source (no key).
#
# Each port converts its own copy of the source, because export checkpoints the
# file it reads. The source is only read by cp and by check 1. The digest of the
# source is taken from a copy made before any port ran.
#
# It does NOT compare bytes. SQLCipher writes a random 16-byte salt at the head
# of page 1 and a random IV per page, so two correct conversions of one source
# are never byte-equal. A byte comparison here would fail on correct output,
# which is why the check is content-based.
#
# Exit codes: 0 every source passed; 1 at least one source failed a check; 2 the
# run could not proceed (a failed build, a missing binary, an unreadable key or
# source, or a sqlite3 failure).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$SCRIPT_DIR/../../../.." && pwd)"
PKG="$REPO/packages/libs/EstateEncryption"
FIXTURES="$SCRIPT_DIR/fixtures/encrypted-format"
# Built by `make build-one DIR=packages/libs/EstateEncryption` into the package's
# own .build tree.
SWIFT_BIN="$PKG/.build/debug/EstateEncryptionConvert"
# Built by the root Makefile's estate-encryption-examples target into the
# cargo-target tree it exports (CARGO_TARGET_DIR := $(CURDIR)/cargo-target), so
# `make clean` and cargo-guard reach it.
RUST_EXAMPLES="$REPO/cargo-target/debug/examples"

# The four gated tables, as one line: the same shape the Swift and Rust convert
# print and the Swift --verify prints.
COUNTS_SQL="SELECT 'drawers=' || (SELECT count(*) FROM drawers)
  || ' kg_facts=' || (SELECT count(*) FROM kg_facts)
  || ' tunnels=' || (SELECT count(*) FROM tunnels)
  || ' recall_trace=' || (SELECT count(*) FROM recall_trace);"

# key.hex holds the key followed by at most one trailing newline. Command substitution
# strips every trailing newline, so the file is read with a sentinel 'x' appended to
# keep its own newlines; then the sentinel and exactly one trailing newline are removed.
# A failed cat skips the printf, so the substitution fails and the || below reports it.
# Any other newline survives and fails the hex check.
KEY="$(cat "$FIXTURES/key.hex" && printf x)" || { echo "cannot read $FIXTURES/key.hex" >&2; exit 2; }
KEY="${KEY%x}"
KEY="${KEY%$'\n'}"
if ! [[ "$KEY" =~ ^[0-9a-fA-F]{64}$ ]]; then
  echo "key.hex must hold 64 hex digits: $FIXTURES/key.hex" >&2
  exit 2
fi

# ── helpers ────────────────────────────────────────────────────────────────

failed_here=0
pass() { printf '   PASS  %s\n' "$1"; }
fail() { printf '   FAIL  %s: %s\n' "$1" "$2"; failed_here=$((failed_here + 1)); }

# need_output <check> <path>: true when the file exists. Otherwise the check
# fails by name, because the step that writes the file did not produce it.
need_output() {
  [[ -f "$2" ]] && return 0
  fail "$1" "no file at $2; the step that writes it did not produce one"
  return 1
}

# expect_stdout <check> <want> <cmd> [args...]: passes when cmd exits 0 and its
# stdout equals <want>. A non-zero exit is reported with its status.
expect_stdout() {
  local check="$1" want="$2" got="" rc=0
  shift 2
  got="$("$@")" || rc=$?
  if [[ $rc -ne 0 ]]; then
    fail "$check" "exit $rc"
  elif [[ "$got" == "$want" ]]; then
    pass "$check"
  else
    fail "$check" "stdout \"$got\", expected \"$want\""
  fi
}

# digest_of <check> <db> [key]: sets DIGEST to the Rust digest output. A non-zero
# exit fails the check by name and returns 1.
DIGEST=""
digest_of() {
  local check="$1" rc=0
  shift
  DIGEST="$("$RUST_EXAMPLES/digest" "$@")" || rc=$?
  if [[ $rc -ne 0 ]]; then
    fail "$check" "rust digest exit $rc"
    return 1
  fi
}

# rows_of <digest-output> <table>: the N of that table's "<table> rows=N digest=..."
# line, or nothing when the digest has no such line.
rows_of() {
  awk -v t="$2" '$1 == t && $2 ~ /^rows=/ { sub(/^rows=/, "", $2); print $2 }' <<< "$1"
}

# count_of <counts-line> <table>: the N in "<table>=N" of an expected counts line.
count_of() {
  awk -v k="$2" '{ for (i = 1; i <= NF; i++) { split($i, kv, "="); if (kv[1] == k) print kv[2] } }' <<< "$1"
}

# rows_check <check> <counts-line> <digest-output>: the digest's rows= for each of
# the four gated tables equals its count in the counts line.
rows_check() {
  local check="$1" counts="$2" digest="$3" t want got bad=""
  for t in drawers kg_facts tunnels recall_trace; do
    want="$(count_of "$counts" "$t")"
    got="$(rows_of "$digest" "$t")"
    if [[ "$got" != "$want" ]]; then
      bad="$bad $t rows=${got:-missing} want $want;"
    fi
  done
  if [[ -z "$bad" ]]; then pass "$check"; else fail "$check" "row counts differ:$bad"; fi
}

# content_check <check> <digest> <source-digest>: passes when the two full digest
# outputs are equal. The TOTAL line folds every table, so it names the mismatch.
content_check() {
  if [[ "$2" == "$3" ]]; then
    pass "$1"
  else
    fail "$1" "digest differs from the source's; TOTAL \"$(tail -1 <<< "$2")\", source \"$(tail -1 <<< "$3")\""
  fi
}

# ── build ──────────────────────────────────────────────────────────────────

echo "── build"
make -C "$REPO" estate-encryption-examples \
  || { echo "build failed: make estate-encryption-examples" >&2; exit 2; }
make -C "$REPO" build-one DIR=packages/libs/EstateEncryption \
  || { echo "build failed: make build-one DIR=packages/libs/EstateEncryption" >&2; exit 2; }
for bin in "$RUST_EXAMPLES/convert" "$RUST_EXAMPLES/digest" "$SWIFT_BIN"; do
  [[ -x "$bin" ]] || { echo "build did not produce $bin" >&2; exit 2; }
done

# ── sources ────────────────────────────────────────────────────────────────

work="$(mktemp -d "${TMPDIR:-/tmp}/estate-encryption-cross-port.XXXXXX")" \
  || { echo "cannot create a scratch directory" >&2; exit 2; }
trap 'rm -rf "$work"' EXIT

if [[ $# -eq 0 ]]; then
  # sqlite3 exits 1 when a statement in the batch fails, so a broken fixture stops here.
  plain="$work/encrypted-format.sqlite"
  sqlite3 "$plain" < "$FIXTURES/source.sql" \
    || { echo "sqlite3 could not build the fixture from $FIXTURES/source.sql" >&2; exit 2; }
  # The rowid-gap source is source.sql followed by rowid-gap.sql, one batch, so the
  # four gated tables it counts are the same ones the plain source holds.
  gap="$work/rowid-gap.sqlite"
  { cat "$FIXTURES/source.sql" "$FIXTURES/rowid-gap.sql"; } | sqlite3 "$gap" \
    || { echo "sqlite3 could not build the rowid-gap fixture from $FIXTURES/source.sql and $FIXTURES/rowid-gap.sql" >&2; exit 2; }
  set -- "$plain" "$gap"
fi

total=$#
failed_sources=0
index=0
for source in "$@"; do
  index=$((index + 1))
  name="$(basename "$source" .sqlite)"
  dir="$work/$index"
  mkdir "$dir" || { echo "mkdir $dir failed for $source" >&2; exit 2; }
  failed_here=0
  echo "── $name"

  # 1. source counts: the expected line for every check below.
  expected="$(sqlite3 -readonly "$source" "$COUNTS_SQL")" \
    || { echo "sqlite3 could not count the gated tables of $source" >&2; exit 2; }
  echo "   expected: $expected"
  cp "$source" "$dir/swift-src.sqlite" || { echo "cp to $dir/swift-src.sqlite failed for $source" >&2; exit 2; }
  cp "$source" "$dir/rust-src.sqlite" || { echo "cp to $dir/rust-src.sqlite failed for $source" >&2; exit 2; }
  cp "$source" "$dir/ref.sqlite" || { echo "cp to $dir/ref.sqlite failed for $source" >&2; exit 2; }
  ref_rc=0
  ref_digest="$("$RUST_EXAMPLES/digest" "$dir/ref.sqlite")" || ref_rc=$?
  if [[ $ref_rc -ne 0 ]]; then
    echo "rust digest could not read $source (exit $ref_rc)" >&2
    exit 2
  fi

  # 2. convert: each port prints the expected counts line.
  expect_stdout "swift convert" "$expected" \
    "$SWIFT_BIN" "$dir/swift-src.sqlite" "$dir/swift.enc" "$KEY"
  expect_stdout "rust convert" "$expected" \
    "$RUST_EXAMPLES/convert" "$dir/rust-src.sqlite" "$dir/rust.enc" "$KEY"

  # 3. cross-open: Swift reads the Rust output; Rust reads the Swift output.
  if need_output "swift --verify of the rust output" "$dir/rust.enc"; then
    expect_stdout "swift --verify of the rust output" "$expected" \
      "$SWIFT_BIN" --verify "$dir/rust.enc" "$KEY"
  fi
  swift_digest=""
  if need_output "rust digest of the swift output: row counts" "$dir/swift.enc" &&
     digest_of "rust digest of the swift output: row counts" "$dir/swift.enc" "$KEY"; then
    swift_digest="$DIGEST"
    rows_check "rust digest of the swift output: row counts" "$expected" "$swift_digest"
  fi

  # 4. content: the full digest of each port's output equals the source's.
  if [[ -n "$swift_digest" ]]; then
    content_check "content: swift output digest == source digest" "$swift_digest" "$ref_digest"
  else
    echo "   SKIP  content: swift output digest == source digest (its digest did not run; see above)"
  fi
  rust_check="content: rust output digest == source digest"
  if need_output "$rust_check" "$dir/rust.enc" &&
     digest_of "$rust_check" "$dir/rust.enc" "$KEY"; then
    content_check "$rust_check" "$DIGEST" "$ref_digest"
  fi

  if [[ $failed_here -eq 0 ]]; then
    echo "   $name: all checks passed"
  else
    echo "   $name: $failed_here check(s) failed"
    failed_sources=$((failed_sources + 1))
  fi
done

echo ""
if [[ $failed_sources -eq 0 ]]; then
  echo "cross-port conformance: PASS ($total database(s))"
else
  echo "cross-port conformance: FAIL ($failed_sources of $total database(s))"
  exit 1
fi
