# OBSERVERSINK changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from OBSERVERSINK_INTERFACE.md on 2026-11-11

### 1.9.1 -- 2026-11-10

- 2026-11-09 — agent-ad42614ea0752d3b4: ObserverSink rounds stored timestamps to the nearest millisecond in both ports (Rust now follows Swift and the PersistenceKit codec), and prints aggregate and retention-cutoff text with that codec. A newest-across-estates topology read breaks a tie on equal instants by the smallest estate in UTF-8 byte order, and the monitoring setter writes source "user" before the flag. The remaining race with open()'s migration is recorded as needing a ruling.

### 1.9.0 -- 2026-11-09
MINOR: paired with OBSERVERSINK_SPEC 1.9.0; no public surface change (the Rust linked-engine guard tests are restored; they are not part of the concordance).

### 1.8.3 -- 2026-11-08
PATCH: paired with OBSERVERSINK_SPEC 1.8.3; concordance records both ports' tests for named-query filtering, the empty name set, the direct dropbox filter and metric count.

### 1.8.2 -- 2026-10-28
PATCH: paired with OBSERVERSINK_SPEC 1.8.2. The Rust `receive` doc states that
its `stderr` logging is best effort: a failed write is dropped, never panicked,
and changes no count. The sink concordance row names the Rust broken-`stderr`
test. No signature change; Swift is unchanged.

### 1.8.1 -- 2026-10-28
PATCH: version paired with OBSERVERSINK_SPEC 1.8.1, which corrects the
description of the `created` state in SPEC §4.5 and the coverage statement for
the monitoring-default migration in SPEC §9. The interface text is unchanged:
no signature, contract or code change.

### 1.8.0 -- 2026-10-28
Added the not-open refusal to both ports: Swift `StatsStore.notOpenReason` and
`StatsStore.isNotOpenRefusal(_:)`, Rust `StatsStore::NOT_OPEN_REASON` and
`StatsStore::is_not_open_refusal`, with concordance rows. `init`/`new`, `open`
and `close` state the lifecycle of OBSERVERSINK_SPEC §4.5: every public I/O
method refuses with `backendUnavailable` and that reason before a successful
`open()` and after `close()`; `open()` after `close()` refuses; a second
`open()` is idempotent. This enforces the documented "call `open()` before
I/O" precondition; signatures are unchanged. The close shape-difference
bullet now states that the two ports differ in signature only. Both sinks
log a not-open refusal once per condition and other errors per sample,
labelled by the flag read or the insert.

### 1.7.2 -- 2026-10-26
Reworded the monitoring-default seeding and migration references as direct behavior descriptions (K-713); no contract changes.

### 1.7.1 -- 2026-10-25
Clarified historical attribution per K-7; no contract changes.

### 1.7.0 -- 2026-10-20
Retention in both ports deletes rows strictly before the cutoff or with stored
ISO-8601 TEXT `ts >= "9999-12-31T23:59:59.000Z"`, covering the entire
clamp-ceiling second. The Swift and Rust retention docs state that the return
count includes ceiling rows, the preceding second is kept unless before the
cutoff, and the `retention_cutoff` control row still records the caller's
cutoff. Public signatures are unchanged; paired metric/event regression tests
are listed in OBSERVERSINK_SPEC §9.

### 1.6.0 -- 2026-10-18
Synced to the code (per K-7); takes the kit version
shared with OBSERVERSINK_SPEC, which was skewed at 1.5.0. `schemaVersion` /
`SCHEMA_VERSION` are 6 and the ladder is v1→v6 with four indices. The shape-
difference list drops two bullets that no longer hold: both ports replay the
v4→v5 `dropIndex`, and both write the same tag JSON bytes (SPEC §4.1). No
public signature changed.

### 1.4.1 -- 2026-10-14
Rust `open()` now matches Swift on the monitoring-default migration
(observer-monitoring-parity): the Rust `open()` doc drops its Known-gap lines,
the shape-difference bullet for the `open()` migration is removed, and the
"Stats store" concordance row is Confirmed.

### 1.4.0 -- 2026-10-14
Synced to the code (spec-sync); takes the kit version shared with OBSERVERSINK_SPEC.
`schema` comment lists four tables. `open()` docs name the seed-if-absent rules
and the monitoring-default migration. `queryMetrics` / `queryEvents` / `writeTopologySnapshot`
show their default arguments; `writeTopologySnapshot` documents the UTF-8 throw.
Swift `DropboxMetricAggregate` is shown nested in `StatsStore`. Retention docs
state the return value and the unused `now`. The shape-difference list gains the
nested aggregate, the `open()` migration Known gap and the Rust no-`dropIndex`
divergence; the concordance marks the `open()` gap. Front matter gains `description`.
The Swift `receive` doc gives the real order (cap, Task, flag). The filtered-query
and count rows record their Swift-only test coverage. The tag-JSON byte
difference is listed.

- **v1.3 (2026-08-15)** (PH-01 delta: two-sided clamp) negative limits
  now floor to 0 (SQLite LIMIT -1 = unbounded guard); Rust twin
  unaffected (usize). Upper cap unchanged.
- **v1.2 (2026-08-15)**: PH-01: documented the named-query row cap.
  `queryMetricsByNames` / `query_metrics_by_names` now clamp a supplied
  `limit` to `maxMetricRowsPerNamedQuery` / `MAX_METRIC_ROWS_PER_NAMED_QUERY`
  (8192) in both ports; new public constant added. Nil/None-limit behavior
  unchanged.
- **v1.1 (2026-06-06)**: prior surface (changelog section introduced in v1.2).

## Earlier entries, moved from OBSERVERSINK_SPEC.md on 2026-11-11

### 1.9.1 -- 2026-11-10

- 2026-11-09 — agent-ad42614ea0752d3b4: ObserverSink rounds stored timestamps to the nearest millisecond in both ports (Rust now follows Swift and the PersistenceKit codec), and prints aggregate and retention-cutoff text with that codec. A newest-across-estates topology read breaks a tie on equal instants by the smallest estate in UTF-8 byte order, and the monitoring setter writes source "user" before the flag. The remaining race with open()'s migration is recorded as needing a ruling.

### 1.9.0 -- 2026-11-09
MINOR (VERSIONING.md §3.3): Rust restores the two linked-engine guard tests,
`linked_sqlite_version_number_is_3_53_1` and
`linked_sqlcipher_cipher_version_starts_with_4_16_0`; Rust-only, no Swift twin.
Test inventory: Swift 61; Rust 14 unit + 57 integration = 71.

### 1.8.3 -- 2026-11-08
PATCH: both ports test named-query filtering, the empty name set, the direct dropbox filter, metric count and the explicit monitoring setter's `monitoring_source = "user"` write for both `false` and `true`.
Test inventory: Swift 61; Rust 14 unit + 55 integration = 69; the SQLCipher link anchor has no tests.

### 1.8.2 -- 2026-10-28
PATCH: the Rust sink's logging is best effort. Its three `stderr` lines
(not-open refusal, flag-read failure, store-write failure) were written with a
print that panics when the write fails, so EPIPE on a `stderr` pipe whose
reader had exited panicked the emitter, against I-3. A failed write is now
dropped; the line bytes, labels, counts and the once-per-condition latch are
unchanged. §8 states the best-effort rule for both ports, §10 I-3 adds it,
§9 adds coverage item 19 (Rust only) and recounts Rust: 14 unit + 52 in the
test binary = 66. Swift is unchanged (OSLog).

### 1.8.1 -- 2026-10-28
PATCH: two descriptions corrected to match the code; no contract, code or test
change. §4.5: `created` is defined as `open()` not yet having succeeded on the
instance, with every public I/O method refused, in place of "no storage
operation has run": construction already opens the SQLite connection and
creates the file if absent, and a failed `open()` leaves the store `created`
after it has declared the schema or seeded control rows. §9: the
`monitoring = "1"` with no `monitoring_source` row arm of the §6 migration is
tested in both ports (Swift `monitoringOnWithoutSourceSeedsDefault`, Rust
`monitoring_on_without_source_seeds_default`), in place of the statement that
neither port tests it. Test counts are unchanged.

### 1.8.0 -- 2026-10-28
§4.5 (new): the store lifecycle, `created` → `opened` → `closed`, the same in
both ports. `open()` is the only point where the schema is declared; every
public I/O method refuses before a successful `open()` and after `close()`
with `backendUnavailable` carrying the fixed reason `StatsStore.notOpenReason`
/ `StatsStore::NOT_OPEN_REASON`, identified by `isNotOpenRefusal` /
`is_not_open_refusal`. A closed store cannot be reopened; a second `open()`
is idempotent. This enforces the documented "call `open()` before I/O"
precondition. §6 and §8: the sink logs a not-open refusal once per condition
and drops the samples; other errors are logged per sample, labelled by the
flag read or the insert. §10 I-3 states both. §9: added coverage item 18 (six
same-named lifecycle tests per port) and recounted: Swift 60; Rust 12 unit +
52 in the test binary = 64.

### 1.7.2 -- 2026-10-26
Reworded the monitoring-default seeding and migration references as direct behavior descriptions (K-713); no contract changes.

### 1.7.1 -- 2026-10-25
Clarified historical attribution per K-7; no contract changes.

### 1.7.0 -- 2026-10-20
§7: retention also deletes the entire clamp-ceiling second, using stored
ISO-8601 TEXT `ts >= "9999-12-31T23:59:59.000Z"`, to prune rows from Rust
callers that supplied epoch milliseconds as seconds. The return count
includes ceiling rows; `retention_cutoff` still records the caller's cutoff.
§4.1: both ports clamp; Swift's upper-out-of-range encoding is `.999Z`, while
Rust clamps whole seconds and retains the input fraction. §9: added the four
ceiling-retention regression tests and recounted the files: Swift 54;
Rust 45 conformance + 11 unit + 2 engine-linkage tests = 58.

### 1.6.0 -- 2026-10-18
Synced to the code (per K-7); takes the kit version
shared with OBSERVERSINK_INTERFACE, which was skewed at 1.4.1. §5: schema
version 6 and the v6 `idx_metric_samples_name_ts` index; both ports replay the
v4→v5 `dropIndex`, so the Rust port note is removed. §4.1: the metric index
list gains the v6 index and the event index; the tag JSON byte form is now
written by both ports (the Swift Known gap is closed) and the vectors V1-V6 and
D1 are cited. §2: module tree names `SeedRaceAndTagBytesTests.swift` and the
four indices. §9: test counts (Swift 52, Rust 11 + 43) and coverage items 15
and 16.

### 1.5.0 -- 2026-10-17
R-87. §4.1: the tag JSON bytes are a contract: bytewise key order, `/`
unescaped. Rust conforms; the Known gap now names Swift as the port to change.
§4.3: several processes open the store, so seed-if-absent is atomic, and a
second opener that loses the race neither fails nor overwrites.

### 1.4.1 -- 2026-10-14
Rust `StatsStore::open()` now matches Swift and §6 (observer-monitoring-parity):
`monitoring_source` is seeded only on a fresh store, and an existing store with
`monitoring = "0"` and no source row keeps monitoring off with source
`"unknown"`. §4.3 drops the Swift-only qualifier; §6 drops the Rust Known gap.
§9: both ports gain the two flip-case tests (Swift 37+1, Rust 32 conformance
+ 8 unit) and coverage item 2 and the closing note say so.
§6: the third migration bullet states the condition both ports apply (source
row absent and `monitoring` not `"0"`), not only `monitoring = "1"`.

### 1.4.0 -- 2026-10-14
Synced to the code (spec-sync); takes the kit version shared with
OBSERVERSINK_INTERFACE. §2 adds `SchemaLadderEndTests.swift` and the platform
floor. §3 adds MootProductIdentity and the consumer table. §4.1: both ports take
epoch seconds (not `Date`); the composite index and the sorted-key tag encoding
are listed. §4.3: the exact seed-if-absent rules for each control row. §4.4: the
UTF-8 payload rule per port. §5: the v5 composite index is `(dropbox_id, name,
ts)` ascending; the Rust no-`dropIndex` divergence is recorded. §6: the monitoring-default
migration cases are spelled out; the flag read is a store read on every sample;
the Rust gap on the `"0"`/no-source case is recorded as a known gap. §4.1: the
tag JSON bytes differ across ports (Known gap). §4.3: the `monitoring_source`
seeding rule is Swift's; Rust's differs (Known gap §6). §8: the Swift order is
cap, then Task, then flag read. §9 item 2 no longer claims the source value is
asserted. §7: strict
`<`, return value, and the use of `now`. §9: test counts (36 Swift / 38 Rust)
and coverage brought up to date. §11: the window capacity belongs to the
resident observer.

### 1.1.0 -- 2026-06-14
Prior surface (changelog section introduced in 1.4.0).

## 1.10.0 -- 2026-11-11

- 2026-11-11 — agent-a0daa12b58c4d8b0e (observer-test-groups, rule 11, S-456): ObserverSink moves its SQLite-backed Swift and Rust tests to the integration group (own targets, test = false) and retires the slow: reasons; six integration-kind tests stay in src, named as the known wrong group.
- 2026-11-11 — doc-level-restate-2 (R-205, R-351, R-352, R-353, S-462): The rulings register restates the dropped document levels and lands R-351 (Doc-Level lines), R-352 (ARIA_LEXICON trust values) and R-353 (first-promote figures, counted over the first promotion's range: 2,336 first-parent commits of which 813 merges in total and 30 on the first-parent line; 1,186 reached only through second parents); R-205 item 3 names which ruling item removes each source scan. No code change.

## 1.10.1 -- 2026-11-12

- 2026-11-12 — agent-a3aa4856a58621c00 (OBSERVERSINK_SPEC §9 items 18-19): the Rust seed-race and sink tests move to the integration program, which the new test-seams feature compiles; set_seed_hook and the refusal counters are test-only pub items behind that feature, enabled for every test run of the crate by moot-test metadata. Swift integration target declared only under GROUP=integration; the unit target drops its unused dependencies. No public surface change.

## 2.0.0 -- 2026-11-22

- 2026-11-22 — agent-a4c948229fbab5d63 (no K or R id recorded): ObserverSink's SQLite stats store and its persistence sink are split into one symbol or extension per file in Swift and Rust, and the store's schema stays at version 6. The public surface is unchanged in both ports, and the zone guide follows the new files. Moves and comment corrections only; no behaviour change.

## 2.1.0 -- 2026-11-28

- xolorwvoloxosstywpkpovmzxxokrtvu: ObserverSink: open()'s monitoring migration is one transaction, and close() waits for admitted calls (both ports)
- nvnxuuwptvmysyvtoxvwxnykmxmwmtwy: orc: lane SPEC text (R-369) and public twins: MOOTFOUNDATIONMODELSKIT B-4 and the MOOTINTENTKIT capture row (grant-floor's contract), OBSERVERSINK SPEC (one-transaction migration, close waits for admitted calls), public twins of GENIUSLOCUSKIT_INTERFACE, LOCUSKIT_INTERFACE, OBSERVERSINK_INTERFACE and PERSISTENCEKIT_SPEC regenerated from their sources; R-376 and R-377; MODEL_ENGINE_TARGETS model-preparation and licensing sections move to a private engineering note

## 2.2.0 -- 2026-12-09

- tzlslsntonyszxlxplvrlmlkpknszovl: land tzlslsntonyszxlxplvrlmlkpknszovl (zone/orc)
- skspkoqonmpxnoypsszquxstntolxxql: land skspkoqonmpxnoypsszquxstntolxxql (zone/orc)
- tllmtlqospxsrmwwkpluqqwruoptvuuk: land tllmtlqospxsrmwwkpluqqwruoptvuuk (zone/orc)

## 2.2.1 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 2.2.2 -- 2026-12-23

- nxntrknwklklosqqylopuonzzkpnlrrt: docs(orc): reapply the designer's spec work held back for the recovery batch: ADRs 0206-0230 with their spec and interface lines, public twins and jin.toml (the reverse of the recovery back-out; ConvergenceKit spec lines already on develop)

## 3.0.0 -- 2026-12-28

- pvvolnytmylxxkuoyksowlvnvulntsqr: land pvvolnytmylxxkuoyksowlvnvulntsqr (ObserverSink)
- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)

## 4.0.0 -- 2026-12-28

- uvsxtssqvsqmvnyrsyszvmyzxxyqqnmo: land uvsxtssqvsqmvnyrsyszvmyzxxyqqnmo (ObserverSink)
