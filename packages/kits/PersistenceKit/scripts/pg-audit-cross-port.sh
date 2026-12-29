#!/usr/bin/env bash
# pg-audit-cross-port.sh: the cross-port PostgreSQL audit test (ruling R-35,
# PERSISTENCEKIT_SPEC B-10).
#
# One database, the two ports in turn. Step k runs one port's
# cross_port_audit_step test (Rust: odd steps, Swift: even steps) with
# PK_AUDIT_CROSS_URL and PK_AUDIT_CROSS_STEP set: the test checks that the
# estate holds exactly events 1..k-1, as the other port wrote them, then
# appends event k. Step 5 (Rust) checks all four. So each port opens, reads
# and appends to an audit table the other port wrote, in both directions.
#
# Needs the scratch cluster: `make pg-up` first. Every build and test goes
# through make. The database is dropped on exit, pass or fail.
#
# Usage: packages/kits/PersistenceKit/scripts/pg-audit-cross-port.sh
set -euo pipefail

root="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
kit="packages/kits/PersistenceKit"

# The server URL make exports while the pg-up cluster is alive, read through
# make itself so env.mk is never parsed here.
base="$(printf 'include Makefile\npk-print-pg-url:\n\t@echo $(PERSISTENCEKIT_PG_URL)\n' \
        | make -s -C "$root" -f - pk-print-pg-url)"
if [[ -z "$base" ]]; then
    echo "pg-audit-cross-port: no scratch cluster; run make pg-up first" >&2
    exit 2
fi

# A lowercase hex name needs no quoting beyond the DDL's double quotes.
db="moot_test_cross_$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')"
# Only the database name in the URL changes; userinfo and query are kept.
url="$(python3 -I -c 'import sys, urllib.parse as u; p = u.urlsplit(sys.argv[1]); print(u.urlunsplit(p._replace(path="/" + sys.argv[2])))' "$base" "$db")"

psql "$base" -v ON_ERROR_STOP=1 -q -c "CREATE DATABASE \"$db\""
cleanup() { psql "$base" -q -c "DROP DATABASE IF EXISTS \"$db\" WITH (FORCE)" >/dev/null 2>&1 || true; }
trap cleanup EXIT

for step in 1 2 3 4 5; do
    echo "pg-audit-cross-port: step $step"
    if (( step % 2 == 1 )); then
        PK_AUDIT_CROSS_URL="$url" PK_AUDIT_CROSS_STEP="$step" \
            make -C "$root" test-one DIR="$kit/rust" \
            CARGO_TEST_ARGS="--test postgres_audit_layout cross_port_audit_step"
    else
        PK_AUDIT_CROSS_URL="$url" PK_AUDIT_CROSS_STEP="$step" \
            make -C "$root" test-one DIR="$kit" SWIFT_TEST_ARGS="--filter crossPortAuditStep"
    fi
done
echo "pg-audit-cross-port: both directions pass"
