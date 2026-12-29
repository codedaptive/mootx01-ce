# TESTING changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from TESTING.md on 2026-11-16

### 1.1.0 -- 2026-11-06

Keychain custody tests use the in-memory item backend without Keychain access (R-326, S-377).

### 1.0.0 -- 2026-11-04

States the test-only forward's packaging, scope coverage, zone/integration proof
split, named shipped products and absent symbols, and keychain isolation rules.

## 1.1.1 -- 2026-11-16

- 2026-11-16 — agent-ada10adbcaa485fd3 (no K or R id): the reserve-12 recipe comment in historical_reserve12.sql points at its provenance file for the generation command; the recipe SHA-256 (40129491…) and size (2886 bytes) are re-pinned in the provenance and the .sha256 manifest; PersistenceKit TESTING.md says its proof checks build no release artifact. No code or executable SQL changes.

## 1.1.2 -- 2026-11-17

- 2026-11-16 — agent-a9e6085f2267cb4c9 (no K or R id; S-594 item 5): PersistenceKit's TESTING.md and a fixture doc comment name this package, not the team zone, for the proof lanes; no behaviour changes.

## 1.1.3 -- 2026-11-28

- pntqtwwtmqwkzkppruwkpmkunnulwzqu: PersistenceKit: index-drop window for bulk writes (withIndicesDropped / with_indices_dropped, both ports); admission, pg_test_support, validateProjectedColumns and withSQLiteInitializeOverride split into one-symbol files (moves only); Rust bulk-write and deferred-checkpoint brackets close on a panic unwinding out of the body and refuse a lock poisoned at entry; public Rust format_iso8601_epoch_seconds (f64 seconds, Swift-exact rounding) with a shared fixture in both ports; the InMemory-only index-drop default tests move to the unit group; INTERFACE states the new entries and the public twin is regenerated
- vuopqmnyyovrzpkswwtuxurnznnuzwst: PersistenceKit: INTERFACE's Rust test-seam list names fail_next_catalog_read_for_test and fail_next_window_statement and says which three seams are ungated; TESTING.md's Makefile cite follows the file
