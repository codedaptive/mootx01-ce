---
title: PersistenceKit Specification
version: 15.0.1
status: draft
date: 2026-12-28
description: "Behavioral specification for PersistenceKit: invariants, conformance requirements, and the contract it guarantees."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/PERSISTENCEKIT_INTERFACE.md
  - docs/reference/SUBSTRATELIB_SPEC.md
  - docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md
  - docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#41-persistencekit-contract
  - docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#42-vector-ownership-correction
purpose: |
  PersistenceKit is the storage-abstraction layer of the substrate.
  It defines one `Storage` protocol: surfacing a RowStore, BlobStore,
  AuditLog, and StorageObserver: and ships three conforming backends
  behind it: SQLite, PostgreSQL, and InMemory (tests). PersistenceKit
  owns no vector-search engine: dense-embedding k-NN lives solely in
  SynapseKit (the vector-ownership contract). What every backend guarantees instead is the
  vector-storage ACCOMMODATION contract: it accommodates vector
  workloads' storage needs (vector-payload round-trip, bulk hydration at
  scale, count, delete) through the general RowStore / BlobStore surfaces.
  Consumers declare their schema as typed Swift structs and reach storage
  only through the protocol; no consumer names a backend's internal types.
  The companion INTERFACE document carries the signatures.
---

# PersistenceKit Specification

## § 1: What this package is

PersistenceKit is the substrate's storage seam. Every kit that needs to
persist rows, blobs, or audit events talks to one protocol
(`Storage`) and never to a database driver. `Storage` surfaces five
sub-stores: a `RowStore` (typed row I/O), a `BlobStore` (opaque byte
I/O), an `AuditLog` (append-only HLC-ordered event persistence), a
`StorageObserver` (change notification), and a `DatasetStore` (typed
tabular I/O for user-defined dataset tables, MX-TAB-1). Three backends
conform: SQLite (file-backed, WAL), PostgreSQL (pooled), and InMemory
(the test and conformance reference). `StorageIntrospection` is a
separate optional-capability protocol, not a `Storage` requirement.
The DatasetStore is available on all three backends, in both ports
(SQLite, InMemory, and PostgreSQL: Swift `PostgreSQLDatasetStore`, Rust
`PgDatasetStore`); see B-18.

PersistenceKit owns no vector-search engine. An earlier wording, "Storage
surfaces a VectorIndex", was a wording defect; the intent was a
storage-CAPABILITY guarantee, not a per-backend k-NN engine (the vector-ownership contract).
Dense-embedding k-NN lives solely in SynapseKit. What every backend
guarantees instead is the **vector-storage accommodation contract**:
it MUST support vector workloads' storage needs (vector-payload
round-trip, bulk hydration at scale, count, and delete) through the
general `RowStore` / `BlobStore` surfaces. The accommodation guarantee
is machine-enforced by the cross-backend conformance harness's vector
fixtures (§ 7) and is permanent.

Consumers declare their schema once as plain typed Swift structs
(`SchemaDeclaration` → `TableDeclaration` → `ColumnDeclaration`),
express queries through a closed `StoragePredicate` enum, and wrap every
value crossing the boundary in `TypedValue`. The backend compiles these
declarations and predicates to backend-native DDL and SQL. No SQL string
escapes into the kit layer except through the explicit
`SchemaOperation.custom` migration escape hatch.

This package is a **Kit**: it manages connections, files, pools,
transactions, and migration state, durable, lifecycle-bearing state, in
contrast to a stateless Lib. The eight design questions behind this kit
(schema declaration, predicate tree, transaction model, migration
runner, connection pool, audit coordination, conformance fixtures, and
(as corrected by the vector-ownership contract) the vector-storage accommodation contract in
place of the originally-misworded vector engine) are settled in
`the PersistenceKit contract` and `the vector-ownership contract`; this spec is the
durable contract those decisions produced.

## § 2: Scope

This specification defines:

- The `Storage` protocol and its five sub-store contracts.
- The typed value model (`TypedValue`, `ColumnType`, `Column`).
- Schema declaration and forward-only migration semantics.
- The closed predicate algebra (`StoragePredicate`) and ordering
  (`OrderClause`).
- Generated (computed) columns and their structured expression algebra.
- The transaction model: isolation levels, atomicity, no nesting.
- The vector-storage accommodation contract: every backend round-trips,
  bulk-hydrates, counts, and deletes vector-payload rows through the
  general RowStore/BlobStore surfaces (the vector-ownership contract). PersistenceKit owns no
  k-NN engine.
- Append-only audit persistence and HLC-ordered iteration.
- Change-notification (observer) delivery semantics.
- At-rest encryption modes (1–3) as an estate-configuration concern.
- The automated read-through cache layer: per-backend row caching with
  a tunable sensitivity gate, LRU eviction under a RAM byte ceiling,
  and StorageObserver-driven invalidation.
- The cross-backend conformance obligation (all three backends, one
  fixture suite, identical observable results).
- The dataset store contract (MX-TAB-1): table naming convention
  (`ds_<uuid-no-hyphens>`), table and column identifier validation, BINARY
  collation discipline, PK pre-sort, f64-only float statistics, and
  per-operation behaviors (`createDataset`, `appendRows`, `queryRows`,
  `columnStats`, `dropDataset`). Available on SQLite, InMemory and
  PostgreSQL, in both ports.
- The bounded inventory snapshot (`captureInventorySnapshot`, B-26),
  read-only schema registration (`openExisting`, B-27), table existence
  (`tableExists`, B-32) and the no-tables fact (`hasNoTables`, B-34).
- The WAL checkpoint brackets (`withBulkWrites`, `withDeferredCheckpoints`)
  and the on-demand WAL checkpoint (`checkpointWAL(mode:)` /
  `checkpoint_wal`), B-24, and literal predicates and partial indices (B-25).
- The index-drop window for bulk loads (`withIndicesDropped`, B-36).
- The storage-level primitives upper kits build retention and erasure on:
  the snapshot registry, the GC pin, the erasure ledger and the erasure
  overlay (B-28), and the SQLite shard write and merge (B-29).

This specification does NOT define:

- Vector (dense-embedding k-NN) search: SynapseKit owns it (the vector-ownership contract).
  PersistenceKit backends accommodate vector storage but run no search.
- API signatures: those live in `PERSISTENCEKIT_INTERFACE.md`.
- The audit-event value model, HLC, or fingerprints: those are
  SubstrateTypes' (`SUBSTRATETYPES_SPEC.md`).
- CRDT structure and audit-event generation (eventID, HLC assignment,
  projection): GeniusLocusKit owns those.
- Sync / replication: ConvergenceKit owns those.
- Each consumer's schema content: every consumer kit declares its own
  tables. A standalone and a composed operating profile may declare different
  table sets; GLK's attached CorpusKit profile intentionally omits standalone
  document/passage tables.

## § 3: Position in the kit family

```
SubstrateTypes               (AuditEvent, HLC, Fingerprint256)
MootProductIdentity, IntellectusLib (telemetry floor)
   ▲
PersistenceKit               ← the Storage protocol + value model
   ├── PersistenceKitSQLite      (SQLite, WAL)
   │      └── SQLCipher          (packages/libs/SQLCipher: the vendored amalgamation, CommonCrypto; R-43)
   ├── PersistenceKitPostgreSQL  (PostgreSQL, pooled; postgres-nio, swift-nio-ssl)
   ├── PersistenceKitInMemory    (tests, conformance reference)
   ├── PersistenceKitReplication (StorageReplicator, incremental replication)
   ├── PersistenceKitTestSupport (fault-injecting and block-handle test doubles)
   ├── PersistenceKitSQLiteTestSupport (DEBUG-only initialisation override; test targets only)
   └── PersistenceKitPostgreSQLTestSupport (one throwaway PostgreSQL database per test; test targets only)
   ▲
   ├── LocusKit          (one estate's rows, blobs, audit)
   ├── SynapseKit         (embeddings + in-house k-NN → rows/blobs)
   ├── CorpusKit         (standalone content or attached derived RAG indexes)
   ├── QueueKit          (durable work queue → rows + observer)
   ├── ConvergenceKit    (outbound replication → observer, TableChange)
   └── GeniusLocusKit    (estate composition, opens backends)
```

**Depends on (Swift, `Package.swift`, tools 6.2, platforms macOS 27 /
iOS 27):** in-repo MootProductIdentity, SubstrateTypes (for `AuditEvent`,
`HLC`, `Fingerprint256`, which the value model and audit log carry) and
IntellectusLib (§ 9), EstateEncryption (`packages/libs/EstateEncryption`, which
depends only on SQLCipher; the core target takes it for the display quoter
that writes `StorageError`'s text, ADR 0301, and the SQLite backend for the
estate file classification), and SQLCipher (`packages/libs/SQLCipher`, a
package of its own below PersistenceKit and EstateEncryption, ruling R-43);
external
postgres-nio (>= 1.21.0) and swift-nio-ssl (>= 2.25.0), used by the
PostgreSQL backend only. The SQLite backend links the vendored `SQLCipher`
product, not the system SQLite.

**Depends on (Rust, `rust/Cargo.toml`, crate `persistence-kit` 0.1.0):**
in-repo substrate-types, estate-encryption, intellectus-lib and sqlcipher;
external
crates (crates.io) uuid, rusqlite, chrono, postgres, aes-gcm (=0.10.3),
postgres-native-tls, native-tls, and libc (unix only). The SQLite engine is
`rusqlite` 0.44 with features `cache`, `sqlcipher`, `limits` and `modern_sqlite`. `modern_sqlite` selects rusqlite's prebuilt bindings (no bindgen
runs) and supplies the `SqlInputError` variant EstateEncryption matches on. The `sqlcipher`
feature links the in-repo `sqlcipher` crate (`packages/libs/SQLCipher/rust`),
which compiles the vendored SQLCipher 4.21.0 amalgamation on SQLite 3.54.1
with OpenSSL libcrypto.
Feature `test-support = ["pg-test-support", "estate-encryption/test-init-seam"]` enables the `test_support` module, including the unrenamed `SqliteInitializeOverride` and `with_sqlite_initialize_override` re-exports, and compiles the test seams outside `cfg(test)` (debug assertions required; see the SQLite initialisation test-support forward below): `inject_disk_full` and `inject_disk_full_at_next_pre_read` (B-2c) and `gate_waiter_count`, the Rust queue-depth seam on `SqliteStorage` and `InMemoryStorage`. The audit chronology repair (B-10) adds two Rust seams on `SqliteStorage` under the same gate: `repair_connection_total_changes`, which reports the write count of the repair connection, and `repair_connection_accepts_double_quoted_strings`, which reports whether double-quoted strings are accepted on that connection.

**Swift products (8):** PersistenceKit, PersistenceKitInMemory,
PersistenceKitSQLite, PersistenceKitPostgreSQL,
PersistenceKitReplication, PersistenceKitTestSupport,
PersistenceKitSQLiteTestSupport (the separate DEBUG-only SQLite initialisation
forward, linked by test targets only), PersistenceKitPostgreSQLTestSupport (ruling R-26: the per-test PostgreSQL
database helper, linked by test targets only, in this package and in any
other package whose tests open PostgreSQL, so no test target reaches past
PersistenceKit to the driver).

**Swift test targets (7):** PersistenceKitTests,
PersistenceKitConformanceTests, PersistenceKitInMemoryTests,
PersistenceKitSQLiteTests, PersistenceKitPostgreSQLTests,
PersistenceKitReplicationTests, PersistenceKitDatasetTests.

**Test commands:** `make test-one DIR=packages/kits/PersistenceKit` (Swift)
and `make test-one DIR=packages/kits/PersistenceKit/rust` (Rust).
PostgreSQL live tests read the server URL from `POSTGRES_TEST_URL` (Swift) /
`PERSISTENCEKIT_PG_URL` (Rust) and decide by one rule in both ports (R-259
item 4, S-168). A non-empty URL runs the test. With the URL unset or empty,
`POSTGRES_TEST_REQUIRED` set to exactly `1` fails the test; any other value
(absent, empty, `0`, `true`, ` 1`, `11`) skips the live work. Swift cancels
the test, so the runner reports it skipped, not passed. Rust prints a skip line
and returns without asserting; cargo counts the test as passed, so only the skip
line records that it did not run. Rust's rule lives in
`persistence_kit::pg_test_support` under feature `pg-test-support`. After
`make pg-up`, make runs export `POSTGRES_TEST_REQUIRED=1` to the tests; a
missing or empty URL then fails in both ports, so a required run cannot pass
without a server. When the test runs, it opens its own database (I-9a).
Swift creates `moot_test_<pid>_<16 hex>` and hands case cleanup to one
process-wide background dropper without awaiting it. Up to 32 DROPs run
concurrently so they can share forced checkpoints; `dropAll` first awaits
storage closure. A database whose drop has not finished when the process exits
is left for a later process's first-use sweep, which queues a best-effort DROP
for it only once its pid is confirmed dead. On first create, the same dropper sweeps pid-qualified names whose pid is
confirmed dead (`kill(pid, 0)` fails with `ESRCH`), leaving live pids,
unqueryable pids (`kill` fails otherwise), this process and names without a
pid untouched. Every admin connection is closed on every path. Direct Swift `drop` still
awaits its best-effort DROP. Rust creates `moot_test_<pid>_<32 hex>` and
`Drop` queues best-effort cleanup without waiting on one process-wide pool of 8
workers, each reusing one admin connection for its current base URL and discarding
it on error. CREATE DATABASE draws an admin connection from a process-wide pool
keyed by base URL, with at most 4 idle connections per URL, and retries once on
a fresh connection if a reused one fails. The
first create queues a sweep on the same pool. A nonblocking session advisory
lock (`0x6d6f6f7464726f70`, "mootdrop"), held until its queued DROPs finish,
prevents concurrent processes from duplicating a sweep; a busy lock leaves
cleanup to the active sweep or a later process. The sweep considers names matching
`^moot_test_[0-9]+_[0-9a-f]+$`. The sweep excludes this process and confirms a
positive pid dead by Swift's rule: `kill(pid, 0)` fails with `ESRCH`. A live
pid and an unqueryable pid (`kill` fails otherwise) keep their databases.
Both ports' pid-qualified names are eligible, but names without a pid are
untouched. Cleanup unfinished at process exit is left for a later process's
sweep, which queues a best-effort DROP only for a confirmed-dead pid. Rust DROP
and sweep failures print their debug-form underlying cause.

**Consumed by:** LocusKit, SynapseKit, CorpusKit, QueueKit,
ConvergenceKit, GeniusLocusKit (which opens the concrete backends), and
the ARIA surfaces transitively.

### SQLite initialisation test-support forward

PersistenceKit SHALL expose the real SQLite open path's initialisation-refusal
seam to consumer tests without requiring a direct EstateEncryption dependency
or import. The production result SHALL be read first on every open; the seam
replaces only the refusal decision and SHALL NOT fabricate an error above the
real open path. A refused open opens nothing. The resulting error remains
`StorageError.sqliteInitializeFailed(rc:)` (Swift) or
`StorageError::SqliteInitializeFailed { rc }` (Rust).

Swift publishes the separate library product and target
`PersistenceKitSQLiteTestSupport` at `Tests/PersistenceKitSQLiteTestSupport`,
beside, not inside, `PersistenceKitTestSupport`, like
`PersistenceKitPostgreSQLTestSupport`. Plain test-double consumers therefore
do not acquire the SQLite backend or its initialisation seam; every consumer of
the core target acquires EstateEncryption and SQLCipher through it (ADR 0301).
Consumers SHALL add it to test
targets only, never production targets. All its source is under `#if DEBUG`;
the Release route builds the module but exports nothing. Its public API
contains no EstateEncryption type: `SQLiteInitializeOverride` and synchronous
and async `withSQLiteInitializeOverride` (INTERFACE, SQLite initialisation
test-support section). The async overload and its operation closure type SHALL
both be `nonisolated(nonsending)`: the call and closure run on the caller's
isolation and accept non-Sendable consumer closures without an explicit
`isolation:` parameter. The result type SHALL have no `Sendable` constraint.

Rust SHALL declare `test-support = ["pg-test-support", "estate-encryption/test-init-seam"]` and
re-export `SqliteInitializeOverride` and `with_sqlite_initialize_override`
unrenamed through `persistence_kit::test_support`. The production dependency
on estate-encryption stays plain and the feature is off by default. Consumers
SHALL enable `persistence-kit/test-support` in `[dev-dependencies]` only, with
no direct estate-encryption dependency. EstateEncryption's `compile_error!`
rejects this feature without debug assertions: a crate enabling it cannot
compile in a build without debug assertions, including the usual release or
bench profile. `make check-test-init-seam` checks the Rust feature fence.

An override SHALL cache its rc. `initialiserRuns` / `initialiser_runs()` is
0 before the first `result` / `result()` read and 1 afterwards, including
repeated opens through that override. Scoped installation SHALL restore the
previous scope on return, throw/panic and nesting. Swift's TaskLocal is
inherited by child tasks (`async let`, task groups), not `Task.detached`.
Rust's thread-local is closure-scoped and not inherited by spawned threads.
These scope differences are intentional, as is packaging: Swift has two
test-support products for plain doubles and SQLite support; Rust has one
`test-support` feature for both, which also enables the separate `pg-test-support`
feature for the PostgreSQL switch.

**Production-exclusion reading.** Rust's features are off by default; consumers
must enable them only in dev-dependencies. Builds without debug assertions
refuse either feature. Swift's public library product is empty outside DEBUG; SwiftPM
does not enforce test-only use. No production target in the package depends on it,
and no `Sources/` file imports it. EstateEncryption's internal Swift seam remains
compiled into its Release product, reachable only through a testable import.
PersistenceKit's TESTING document states the proof split, exact commands and
named-product inspection (S-279). The zone checks include a Rust test run with
`test-support` off and `make check-test-init-seam`; the self dev-dependency
still enables `pg-test-support` in that test run. The init-seam check does not
check the PostgreSQL feature's release guard. Named shipped-product inspection
runs at the integration gate; no local release-build result is claimed. Rust's
storage-open refusal twin is covered by the routing tests, not the forward tests.

## § 4: Invariants

**I-1 (one protocol, swappable backends):** every consumer reaches
storage through `Storage` and its five sub-store protocols. A consumer
that compiles against `Storage` runs unchanged on SQLite, PostgreSQL, or
InMemory. Backends differ in file format and performance, never in
observable result (§ 7, C-1). The `DatasetStore` sub-store is implemented
by all three backends in both ports; the protocol default throws
`featureGated("datasetStore")` only for a conformer that does not provide
one (B-18, I-23). `openExisting(schema:)` (B-27), `tableExists(_:)` (B-32),
`schemaLedgerVersion(for:)` (B-33) and `hasNoTables()` (B-34) are likewise
implemented by all three backends in both ports; their protocol defaults throw
`featureGated` only for a conformer that does not provide them. The no-tables
fact does not read the ledger: a database with no ledger may still hold tables,
and is not empty (B-34). The backends also agree on the ledger
fact: whether the schema-version ledger exists, and the version it holds for a
kit, read the same on every backend (B-33). The ports agree on every stored
ledger version a Rust declaration can hold (a signed 32-bit integer). There is
one width difference, on SQLite only: Swift reads the stored integer as `Int`
(64-bit) exactly, because a Swift open stamps any `Int` version, while Rust
reads it as `i32` and throws on a stored integer outside that range; so a
SQLite ledger version wider than 32 bits, which only Swift can write, reads on
Swift and is an error on Rust. PostgreSQL reads a stored ledger version as a
signed 32-bit integer in both ports (B-33, rule 3).

**I-1a (vector-storage accommodation):** PersistenceKit owns no vector
search. Every backend MUST accommodate vector workloads' storage needs,
vector-payload round-trip (binary 32-byte and float32 384-d payloads),
bulk hydration of vector rows at scale, count, and delete, through the
general RowStore/BlobStore surfaces. Dense-embedding k-NN lives solely
in SynapseKit (the vector-ownership contract). The conformance harness's vector fixtures
machine-enforce this guarantee on all three backends (§ 7).

**I-2 (raw SQLite, never Core Data):** the SQLite backend is built on
raw SQLite through the vendored amalgamation. Core Data is never used
(project decision).

**I-3 (dates are TEXT ISO-8601):** a `TypedValue.timestamp` is stored as
ISO-8601 UTC text, never as a REAL Unix/Julian timestamp. This holds in
every backend that materializes a date column (project decision; spec
constraint).

The SQLite backend's text is `YYYY-MM-DDTHH:MM:SS.fffZ`: UTC, with exactly
three fraction digits. The two ports write byte-identical text for the same
instant (Swift `ISO8601.string(from:)` in PersistenceKit core, Rust
`timestamp::format_iso8601(ms)`).
- **Calendar.** Proleptic Gregorian: the writer for every year 0001-9999,
  the readers for every four-digit year 0000-9999. The writer
  uses no Julian dates before 1582-10-15, and both readers read every
  accepted shape, offset forms included, in the proleptic Gregorian
  calendar: Swift through its own parser, Rust through chrono.
- **One accept set (both readers).** Swift `ISO8601.date(from:)` and Rust
  `timestamp::parse_iso8601` read an instant from exactly this text, and from
  nothing else:
  - `YYYY-MM-DDTHH:MM:SS`, every field fixed-width ASCII digits, an
    uppercase `T`;
  - optionally `.` and one or more digits, read to the millisecond: both
    readers floor the fraction (digits past the ninth are skipped), so both
    read the same millisecond for every accepted text and never round into
    the next millisecond or second. No writer produces more than three
    digits; for external text with more, `.4996` reads as `.499` and `.9995`
    stays inside its own second as `.999` in both ports, and a Swift `Date`
    read that way writes back that same millisecond. Pinned by the
    reader-only rows of `Tests/Conformance/timestamp_text_edges.tsv`;
  - then an uppercase `Z`, or an offset `+hh:mm` or `-hh:mm` (ASCII sign,
    with the colon), which is applied;
  - a day the month has in the proleptic Gregorian calendar, hour 00-23,
    minute 00-59, second 00-59, offset hour 00-23 and offset minute 00-59;
  - second 60 only before `Z`, read as the next minute's first instant;
  - nothing after the zone.
  Everything else reads no instant in both ports: a lowercase `t` or `z`, a
  space or any other separator (`2026/06/12`), hour 24, a day past the
  month's end (`2023-02-29`, `2026-06-31`; `ISO8601DateFormatter` rolled
  these over into the next month), text after `Z` or after the offset,
  an offset without a colon (`+0200`) or without minutes (`+02`), an offset
  hour or minute out of range (`+24:00`, `+02:60`), a leap second with an
  offset, a U+2212 MINUS SIGN, a comma fraction, a missing seconds field, and
  a day only the Julian calendar has (`1500-02-29`). No writer emits any of
  them (the text writers print a fixed `T`, `Z` and a real clock time), so no
  stored value becomes unreadable. Swift does not use
  `ISO8601DateFormatter` to read. Pinned by the shared fixture
  `Tests/Conformance/timestamp_text_refusals.tsv`, and by matching
  accepted-form cases in both ports (`acceptedFormsReadTheRustInstant`,
  `parse_iso8601_reads_the_accepted_forms_as_swift_does`).
- **Clamp.** Writes clamp to the RFC 3339 range, in milliseconds:
  0001-01-01T00:00:00.000Z (-62135596800000) to 9999-12-31T23:59:59.999Z
  (253402300799999). The ceiling keeps the fraction. Each clamp logs a
  warning. A Swift NaN `Date` writes the epoch, also with a warning.
- **Swift millisecond.** Swift takes the millisecond from a `Date` as
  `floor((timeIntervalSinceReferenceDate + 978307200) * 1000 + 0.5)`. This
  is the rounding `ISO8601DateFormatter` applies, so stored text for
  instants from 1582-10-15 on is unchanged.
  The public `ISO8601.epochMilliseconds(from:)` is that millisecond, clamped.
- **Rust millisecond.** Rust receives integer milliseconds. The clamp is the
  shared `timestamp::clamp_round_trip_ms`.
- **PostgreSQL.** PostgreSQL stores a timestamp in a native TIMESTAMPTZ
  column (never REAL), under the same writer rules as the SQLite text:
  - Both ports bind the clamped millisecond as exactly `ms * 1000`
    microseconds: Swift `ISO8601.epochMilliseconds(from:)` through
    `PostgresTimestampMillis`, Rust `clamp_round_trip_ms` through
    `timestamp_param`.
  - So the stored instant is the one SQLite writes as text: proleptic
    Gregorian, millisecond-exact, within the same bounds.
  - Swift does not bind a Foundation `Date`. Its driver encoding truncates
    Double microseconds (.123 can be stored as .122999) and traps on NaN.
  - Rust does not fall back to the epoch for an out-of-range value; it clamps.
  - Both ports read a TIMESTAMPTZ back as its raw stored microseconds
    floored to the millisecond (the floor the text readers apply to fraction
    digits): Rust `PgTimestampMicros` in `read_value`, Swift
    `PostgresTimestampCell` in the row reader and the strict snapshot reader.
    Swift builds the `Date` with `ISO8601.date(epochMilliseconds:)`, the
    construction `date(from:)` uses, so it is bit-identical to the `Date`
    SQLite reads from the same millisecond's text and to the written `Date`
    InMemory keeps for an instant on a millisecond. Swift does not decode
    PostgresNIO's `Date`: it adds Double microseconds to 2000-01-01 and differs
    in the last bit for many instants outside about 2018 to 2027. Pinned by
    Swift `PostgreSQLTimestampExactTests` and Rust
    `tests/postgres_timestamp_exact.rs`.
  - **Read range.** A read accepts exactly the write clamp's range: the
    floored millisecond must lie in [-62135596800000, 253402300799999]
    (0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z; Swift
    `ISO8601.minRoundTripMilliseconds` / `maxRoundTripMilliseconds`, Rust
    `timestamp::MIN_ROUND_TRIP_MS` / `MAX_ROUND_TRIP_MS`). The last
    microsecond of 9999 floors to the ceiling and is accepted; one microsecond
    before 0001-01-01 floors below the floor and is refused. Year 0000 is not
    accepted, although the text readers accept it, so every value a read
    returns writes back unchanged through every backend.
  - **Refusal.** A stored value outside that range, PostgreSQL's `infinity`
    and `-infinity` included, is never clamped and never read as a far
    instant: both ports raise `corruptStoredValue` / `CorruptStoredValue`
    naming the table and the column, with the stored text
    `postgres read failed: timestamp <V> is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z`,
    where `<V>` is `infinity`, `-infinity`, or
    `<n> microseconds since 2000-01-01T00:00:00Z` with the raw stored count
    (byte-identical in both ports). Every PostgreSQL read refuses it the same
    way: row and transaction reads, dataset rows and column statistics, the
    lenient scan (which skips and counts the row, I-3b) and the inventory
    snapshot in both ports. Rust does not decode chrono's `DateTime<Utc>`
    here: chrono refuses `±infinity` and anything after year 262142 without
    naming the value, and reads years 10000 to 262142. No kit writer can
    store such a value (both clamp); it comes from another writer. Pinned by
    Swift `PostgreSQLTimestampRangeTests` and Rust
    `tests/postgres_timestamp_range.rs` (ruling, 2026-10-17).
  - A timestamp inside a Swift `.array` value prints through
    `ISO8601.string(from:)`.
- **One codec.** A kit that keeps timestamps in a text column of its own
  writes and reads them through the public codec: Swift `ISO8601`, Rust
  `persistence_kit::timestamp` (`format_iso8601`, `parse_iso8601`).
  - **What uses it.** LocusKit's manifest and recall dates (LOCUSKIT_SPEC I-7), the GeniusLocusKit grant
    date reads (GENIUSLOCUSKIT_SPEC I-9a), and the GeniusLocusKit preference-table `updated_at` stamps (below). There is no second parser in either port.
  - **Whole-second form.** The Rust tunnel-ledger times are written with the codec's
    `format_iso8601_whole_seconds`: the same clamp, floored to the second, `...:SSZ`. Its Swift twin is
    `ISO8601.wholeSecondString(epochMilliseconds:)`, which writes the same bytes. Recall-trace times and
    recall-window bounds are in the millisecond form in both ports (LOCUSKIT_SPEC I-7). The GeniusLocusKit
    preference table stamps `estate_preferences.updated_at` in the whole-second form in both ports, and its
    audit HLC takes the same clamped millisecond (Rust `clamp_round_trip_ms`, applied once), so the stamp and
    the HLC agree.
  - **Grant writer.** The GeniusLocusKit grant writer stores `issued_at`, `revoked_at` and
    `decay_started_at` as native timestamps in both ports (Swift `.timestamp`, Rust
    `TypedValue::Timestamp` from `epoch_millis_from_secs`), so this clamp and text writer apply on SQLite and
    the TIMESTAMPTZ binding on PostgreSQL (GENIUSLOCUSKIT_SPEC I-9).
  - **Remaining formatter.** One Swift formatter of its own remains: LocusKit's
    `TunnelReviewLedger.isoTimestamp`, which writes the same bytes as the whole-second form and is
    clamped to the same range. The Swift twin `ISO8601.wholeSecondString(epochMilliseconds:)` is what
    replaces it when LocusKit migrates; this version does not migrate it.
- **Fixture.** The shared fixture `Tests/Conformance/timestamp_text_edges.tsv`
  pins the text; its sibling `timestamp_text_refusals.tsv` pins the refused forms. The live PostgreSQL cases (`PostgreSQLStorageParityTests`,
  `tests/postgres_storage_parity/`) read every row back and compare the
  server's own text for it.

**I-3a (a read error is never NULL; PostgreSQL, both ports):** the
PostgreSQL reader (Swift `decodeCell` / `decodeRow`, Rust
`postgres::read_value`) decodes each column by its declared type. SQL NULL in
a column of an accepted server type (below) reads as `.null` / `Null`. A value the declared type cannot decode (a server
type it does not accept, malformed bytes, a fingerprint that is not exactly 32
bytes) raises `corruptStoredValue` / `CorruptStoredValue` naming the table and
column, on every read: row and transaction reads, dataset rows and column
statistics, and (Rust) the inventory snapshot. It never reads as NULL, because
NULL carries meaning: a grant whose `revoked_at` is NULL is live
(GENIUSLOCUSKIT_SPEC I-9a). JSON and JSONB columns decode from their text; a
fingerprint decodes through `from_wire_bytes` / the 32-byte unpack (B-21).
- **Accepted server types.** Each declared type reads only from the server
  types the DDL emits for it and Rust's decoders accept: `uuid` from UUID;
  `int`, `bitmap` and `hlc` from BIGINT; `text` from TEXT, VARCHAR, BPCHAR,
  NAME and UNKNOWN; `timestamp` from TIMESTAMPTZ; `float` from DOUBLE
  PRECISION; `bool` from BOOLEAN; `blob` and `fingerprint` from BYTEA; `json`
  from JSON, JSONB and TEXT (Swift `postgresServerTypes(readAs:)`). PostgresNIO
  alone is wider (it reads any type as a String or as bytes and widens INT4),
  so Swift checks the type first.
  - The type is checked before nullability, as Rust's row reader does, so a
    NULL in a column of another server type (a drifted column) raises in both
    ports.
  - One narrowing: Rust's `String` also accepts the extension types citext,
    ltree, lquery and ltxtquery, whose OIDs vary per database. Swift refuses
    them. No PersistenceKit DDL emits them.
- **Error text.** It starts "postgres read failed: " and never carries the
  value. Rust adds the driver's message with SQLSTATE 22/23 text withheld.
  Swift adds the decode failure's kind and the server and declared types,
  because PostgresNIO's own error description can carry the cell's bytes.
  One exception, the same in both ports: a timestamp outside 0001-9999
  names its stored value (I-3, **Refusal**), an instant out of range rather
  than row content.
- **Fingerprints across backends.** A fingerprint value that is not 32 bytes
  raises on PostgreSQL in both ports; Rust SQLite returns the bytes as `Blob`.
- **The other Swift PostgreSQL reads** follow the same rule: a blob, a blob
  key, an audit event's optional before-state and reason, a schema-version
  value (the open path and the kit rename; a 32-bit integer, as Rust parses
  it), and the row, audit and dataset
  counts raise `corruptStoredValue` when they do not decode (a count through
  `decodeCount`); only SQL NULL or an absent row reads as absent. A blob must
  be BYTEA.
- **The other Rust PostgreSQL reads** follow it too: the blob, blob size and
  blob key reads, every cell of an audit event (an HLC component outside 32
  bits raises rather than wrapping), the audit row-id and count reads, the row
  and inventory-snapshot counts, and both schema-version reads (the open path
  and the kit rename) go through `read_cell` (counts through `read_count`), and the dataset
  column-statistics counts through `read_cell`. A value the driver cannot
  decode as the asked type raises `CorruptStoredValue` naming the table and
  column; no stored-value read panics and none reads a decode error as 0. A
  `COUNT(*)` is BIGINT on the server, so no stored value can make a count
  unreadable; the counts are strict for the contract, not for a reachable
  case. The server catalogue and statistics reads (`information_schema`,
  `pg_database_size`, `pg_stat_database`, `pg_locks`) read the server's own
  catalogue, not stored values, and keep the driver's `get`, as Swift keeps
  `try?` there.
- **The Swift inventory snapshot** keeps its own strict decoder, which raises
  `typeMismatch` (the snapshot's own contract), never NULL. A timestamp
  outside 0001-9999 raises `corruptStoredValue` there instead, as Rust's
  snapshot does (I-3, **Refusal**); its byte-size preflight sizes
  `±infinity` without failing on the server, so the decoder is what refuses
  it.
- **Going forward only.** Neither port probes or repairs values already
  stored; a value that does not decode raises when it is read.
- **Live gate.** Swift `PostgreSQLStrictReadTests` (an unreadable `revoked_at`,
  a short fingerprint); Rust `tests/postgres_storage_parity/`
  (`postgres_read_error_raises_and_never_reads_as_null`,
  `postgres_jsonb_reads_as_json_and_null`),
  `tests/postgres_lenient_scan_and_strict_reads/` (the blob, key, audit and
  rename reads) and GeniusLocusKit `grant_store_postgres_live`.

**I-3b (lenient scan; every backend that can hold an unreadable value, both
ports):** `querySkipCorrupt` / `query_skip_corrupt` is the corpus scan that
must not fail on one bad row. A row with a value that does not decode
(`corruptStoredValue` / `CorruptStoredValue` from the cell reader) is skipped,
counted in the returned skip count, and every readable row is returned.
A scan that skipped any row logs one summary line per call (Swift OSLog, Rust
stderr): the table, the skip count, and each distinct column and decode
failure once, never a value, except the first stored value of a timestamp
outside 0001-9999 (I-3a). The line is written on every exit once a row was
skipped, including a scan that then fails on another error, before that
error is returned. A scan that skipped nothing logs nothing. A caller
that scans in cycles reports across its cycle from the returned skip count;
the store has no notion of a cycle. Status: not built; the code still logs
each skipped row. Any other error (a decryption failure, the engine,
the connection) fails the scan.
- **Backends.** The SQLite row store and the PostgreSQL row stores (Swift
  `PostgreSQLRowStore`, which also serves a transaction block; Rust `PgRowStore`
  and the transaction-scoped `TxRowStore`) decode row by row. The PostgreSQL
  lenient scan runs the same SELECT as its strict read (the whole-row SELECT,
  or the projected SELECT for a projected scan) and drains every row.
- **Projected reads.** `query(columns:)` (Swift) and `query_projected` (Rust),
  and the lenient projected scan (`querySkipCorrupt(columns:)` /
  `query_projected_skip_corrupt`), return the same result on every backend
  (InMemory, SQLite, PostgreSQL), pooled and transaction-scoped, in both
  ports. `nil` columns or an empty list is a full read, the same rows as
  `query`. A non-empty list returns only the named columns, and each row
  carries only those keys. A projected read selects and decodes only the named
  columns, plus the key metadata a protected column needs to decrypt, which is
  not returned unless named. An unprojected read decodes full rows. So an
  undecodable value in a column the projection does not name neither fails a
  strict projected read nor makes a lenient projected scan skip or count the
  row. The same value in a named column fails the strict read, and the lenient
  scan skips and counts it. The decode rule is observable on the SQLite and
  PostgreSQL row stores, which override the projected methods and decode the
  stored cells. The InMemory backends override the projected read in each port:
  Swift InMemory overrides `query(columns:)`, and Rust InMemory overrides
  `query_projected` and `query_projected_skip_corrupt`. Swift InMemory does not
  override its lenient projected scan, `querySkipCorrupt(columns:)`: that is the
  `RowStore` protocol default, which calls the InMemory `query(columns:)`
  override, so the declaration check below applies to the Swift lenient scan
  too. The default promotes only a whole-read `corruptStoredValue`; it does not
  catch the refusal. The protocol and trait defaults do not push the projection
  down. The Swift `RowStore` default ignores the list and reads full rows. The
  Rust trait default reads the full row and keeps the named keys, so an
  undecodable unnamed cell still fails a read that goes through that default.
  Neither default performs the declaration check below itself. A conformer that
  leaves a projected method to a default performs that check only if the
  override the default calls performs it.
- **Undeclared names (S-190).** A non-empty list that names a column the
  table's declaration does not declare fails the whole read, strict and lenient,
  with `StorageError.undeclaredColumn(table:column:)` (Rust
  `StorageError::UndeclaredColumn { table, column }`). On the row stores the
  refusal is raised before any SQL is issued or any row is read, on SQLite,
  PostgreSQL and InMemory in both ports, pooled and transaction-scoped.
  `CachingRowStore` and `HashingRowStore` forward the call, so the backend they
  wrap raises it. The dataset `queryRows` / `query_rows` refuses an undeclared
  name with the same error, but its order differs: identifier syntax is checked
  before schema discovery, and the declaration check runs before the row SELECT
  (B-18). A lenient read refuses the whole read; it does not skip or count the
  row. The declared set is the
  declaration's `columns` names plus its `generatedColumns` names. The
  declaration machinery adds no implicit column: `row_id`, `hlc` and a key
  column count as declared only where the declaration names them. The key
  metadata the store adds for a protected column is never checked; only the
  caller's names are. The checks run in this order: identifier syntax first,
  for the table and then each column, which raises `invalidIdentifier` (I-21);
  then the declaration, which reports the first undeclared name in caller order.
  An empty or nil list is a full read and is not checked (S-171). A table with
  no declaration has no declaration check, and its projected read is unchanged
  on each backend (the PostgreSQL "Declarations the readers use" bullet states
  what a PostgreSQL read selects for such a table). A read that names only
  declared columns returns exactly what it returned before this rule.
- **Wrappers forward.** Every row store that wraps another forwards the
  lenient call to the store it wraps: `CachingRowStore` and `HashingRowStore`
  in both ports, the LocusKit sensitivity and source-mutation decorators, and
  the GeniusLocusKit derivation sync storage. `CachingRowStore` never admits a
  lenient result to its hot tier and no cached row answers one, because a
  lenient result can be missing rows. `CachingRowStore` and `HashingRowStore`
  in both ports also forward a projected strict read to the store they wrap
  with the columns unchanged. `CachingRowStore` never admits a projected result
  to its hot tier. `countGrouped` / `count_grouped` follows the same rule:
  `CachingRowStore` and `HashingRowStore` forward it to the store they wrap in
  both ports; the cache neither reads nor fills.
- **The protocol default** promotes a whole-read `corruptStoredValue` to an
  empty result with a skip count of 1. It runs only on a store that cannot
  hold an unreadable value (InMemory) or a test double.
- **Point lookups stay strict.** A read by key uses `query`, which raises.
- **Live gate.** Swift `PostgreSQLStrictReadTests` (`liveLenientScan*`: the
  pooled store, a transaction block, a cache-enabled storage); Rust
  `tests/postgres_lenient_scan_and_strict_reads/` (the same three).

**I-3c (TEXT is stored and read whole; SQLite, both ports):** a `.text` value is
bound with its UTF-8 byte count (Swift `sqlite3_bind_text64`, Rust rusqlite) and
read by its byte count (Swift `sqlite3_column_bytes`, Rust rusqlite), so a NUL
and what follows it are stored and read back unchanged. Before 1.40.0 the Swift
binding ended the value at the first NUL on write and on read; no row Swift wrote
can hold one, so its rows read the same. PostgreSQL refuses a NUL in TEXT in both
ports.

**I-4 (closed value model):** the set of `TypedValue` cases and
`ColumnType` cases is closed. Adding a case requires updating every
backend in the same change; backends pattern-match exhaustively. There
is no `Any`-typed or string-typed value escape.

**I-5 (closed predicate algebra):** `StoragePredicate` is a closed enum
with three operator families, logical, comparison, bitmap. Backends
compile every case exhaustively to native SQL. There is no
`additionalParameters` or raw-SQL predicate escape; PersistenceKit
treats predicates as opaque except for compilation.

*NULL is three-valued, on every backend.* SQLite, PostgreSQL and InMemory,
the dataset store included, in both ports, evaluate a `StoragePredicate`
with SQL's three-valued logic: a term is true, false or UNKNOWN. A column
absent from a row is NULL.
- A comparison (`eq`, `neq`, `lt`, `lte`, `gt`, `gte`) whose column is NULL,
  or whose operand is `.null` / `TypedValue::Null`, is UNKNOWN. So
  `eq(col, .null)` and `neq(col, .null)` match no row.
- `in`: an empty list is false. Otherwise a NULL column is UNKNOWN; a NULL
  member never matches and the other members still do, so a non-null value
  that matches no member of a list holding NULL is UNKNOWN.
- `like` (B-30) and the bitmap operators (B-6) on a NULL column are UNKNOWN.
- `not` of UNKNOWN is UNKNOWN. `and` is false if any part is false, else
  UNKNOWN if any part is UNKNOWN, else true. `or` is true if any part is
  true, else UNKNOWN if any part is UNKNOWN, else false.
- A row matches (row-store query, count, update and delete; dataset
  `queryRows`) only when the predicate is true. UNKNOWN matches nothing.
- `isNull` and `isNotNull` are the explicit NULL tests and are never
  UNKNOWN. To keep the NULL rows beside a comparison, write the test out:
  `or([neq(col, x), isNull(col)])`.
- `isText(col)` / `IsText(col)` is the explicit storage-type test, for the
  column types SQLite stores as `TEXT`: text, uuid and timestamp. It is true
  when the stored value is text, false otherwise, never UNKNOWN; NULL and
  absent are false. SQLite renders `typeof(col) = 'text'`, PostgreSQL
  `col IS NOT NULL` (the typed column holds only its declared type), and
  InMemory and the dataset store test that the stored value is text, uuid or
  timestamp. A text column's blob cell is false, so `isText` excludes it (ADR
  0231). SQLite's `TEXT` affinity stores a number as text, so a blob is the
  only non-NULL non-text value such a cell keeps; writing a number to such a
  column is a caller error, and `isText` over that row is not pinned (SQLite
  answers true, InMemory false). On any other column, every backend refuses
  it in both ports before the predicate's SQL runs (a catalog read, such as
  PostgreSQL's schema discovery for an uncached dataset, may come first;
  nothing is written): an undeclared column with `undeclaredColumn`, a column
  of another type with `typeMismatch(expected: .text)`. A SQLite dataset store
  keeps only native column types, so it accepts a native `TEXT` column and its
  refusal names the native type (`INTEGER`, `REAL`, `BLOB`) as the actual
  type. `literalSQL` refuses it. Status: not built.

**I-6 (append-only audit, idempotent on key):** the audit log is
append-only. `append` and `appendBatch` are idempotent on the compound
key `(eventID, hlc)`: re-appending the same event is a no-op. One
`eventID` carried by two different HLCs is a caller error. On SQLite and
PostgreSQL the key's `hlc` is the packed column, so two such HLCs that pack
to one value are kept as one append; InMemory keys on the full HLC and keeps
both. The kit
persists and iterates; it does not enforce CRDT structure or generate
event identities (those are GeniusLocusKit's, per Q7).

**I-7 (forward-only migration, fail-fast):** migration runs forward only,
one transaction per migration, fail-fast. A failure mid-run leaves the
schema at the last successfully committed version; there is no automatic
rollback across committed migrations. Callers inspect
`currentSchemaVersion()` after a failed `migrate`. In multi-kit
deployments (multiple kits sharing one `Storage` instance), use
`currentSchemaVersion(for: kitID)` to query per-kit version; the
no-arg method returns the global maximum across all kits.
`currentSchemaVersion(for:)` reads a ledger that does not exist as 0, on every
backend in both ports, and throws every other failure (a closed connection or
pool, a ledger missing its `version` column, a stored version that is not an
integer, or a stored version wider than the reader takes, which is a value
outside `i32` on Rust SQLite and a value that is not a signed 32-bit integer on
PostgreSQL in both ports; Swift SQLite reads any stored INTEGER exactly);
none of those is read as 0. A
caller that must tell "no ledger" from "no row for this kit" asks
`schemaLedgerVersion(for:)` (B-33).

**Who runs the ladder (ADR 0203, ADR 0204).** The library creates a new store
and runs no step on an existing one. A new store (B-34) is one with no ledger and no
user table: no table in SQLite `main`, and on PostgreSQL an estate schema with
no table (ADR 0178) and no `pk_<id>` schema holding a relation beside it (ADR 0205, ADR 0210). On it,
`open`, `open(schema:)`, `migrate` and the admitted entry `migrateSchema` create the bookkeeping tables (the ledger, SQLite `_storagekit_migrations`
or PostgreSQL `_storagekit_meta`, and the blob table `_storagekit_blobs`, on both backends; ADR 0211), the audit
table in its current layout and its indices, the declared tables, triggers and
indices, and record the declared version and `persistence-kit-layout` at
current, on both backends in both ports. A new store needs no upgrade, so
`migrateSchema` creates it as `open` does rather than refusing it (ADR 0216).
On an existing store at the kit's declared version they run no DDL: a declared
table missing there is not created, because a table added to a declaration is
a ladder hop in the declaring kit, as an index is (ADR 0216). On an existing
store they change nothing below current: a layout below current is refused with
`storageLayoutRequiresMigration(storedVersion: <n>, currentVersion: 1)` (Rust
`StorageLayoutRequiresMigration { stored_version, current_version }`, Python
`StorageError.case == "StorageLayoutRequiresMigration"`; ADR 0179), message
`storage layout requires migration: persistence-kit-layout at <n>, current 1; run mootx01 upgrade`,
and a kit's stored version below
the declared one with the frozen-schema refusal, both naming `mootx01 upgrade`,
and the file is left unchanged. The frozen-schema refusal is its own typed case
in both ports, `frozenSchemaRequiresMigration(kitID:storedVersion:declaredVersion:)`
(Rust `FrozenSchemaRequiresMigration { kit_id, stored_version, declared_version }`),
message `frozen schema requires migration: <kitID>; run mootx01 upgrade`; an
absent ledger or row gives `storedVersion` 0. Callers match it by case, never by
text, and GeniusLocusKit builds its `kitSchema` cause from its three fields
(ADR 0219). A kit's stored version above the declared one
is refused by `open`, `open(schema:)`, `migrate` and the admitted entry
`migrateSchema` alike, before any DDL, with `schemaMismatch(expected:
<declared>, actual: <stored>)` / `SchemaMismatch { expected, actual }`, the
refusal `openAtomically` gives (§ 13 item 4): a newer store needs a newer build,
so this refusal does not name `mootx01 upgrade`, and the file is left unchanged
(ADR 0215). A kit that is new to an existing store is
created, not refused: when the store's layout is current, the ledger holds no
row for the kit and none of the kit's declared tables exists, `open(schema:)`,
`migrate` and `migrateSchema` create that kit's declared tables, triggers and indices and record
its declared version, for that kit only, on both backends in both ports (a
composed estate's kits each reach their own store this way after the first has
made it). A kit with no ledger row but any of its declared tables present gets
the frozen-schema refusal, as a stored version below the declared one does; the
admitted entry `migrateSchema` refuses it the same way and changes nothing, so a
kit whose older stores lack its row writes that row in its own upgrade routine
before it calls the entry (as SynapseKit moves its former-id rows, I-10), and
`openExisting` never creates (B-27). A store with tables but neither the schema
ledger nor `_storagekit_audit` fails with `notAPersistenceKitStore(location:)` /
`NotAPersistenceKitStore { location }` and is never stamped. An absent ledger or
row reads as 0, so a pre-ledger store with `_storagekit_audit` gets the layout
refusal. A PostgreSQL database whose estate schema is empty but which holds a
`pk_<id>` schema with at least one relation in it is an existing store of an
earlier version (the PostgreSQL debris bullet below): the create path refuses
it with the layout refusal, so `mootx01 upgrade` archives it rather than the
library stamping it new. The archive leaves each source schema in place,
emptied, so an emptied `pk_<id>` schema does not make a store existing: after
the archive, a database whose estate schema is still empty is a new store. On
a new store, on both backends in both ports (an empty SQLite file included),
the storage layout upgrade creates no bookkeeping table and stamps nothing, and
the next open creates the store (ADR 0215). Status: on develop the PostgreSQL create path does not
look for `pk_<id>` schemas. The ladder runner below, every hop, every
backfill, conversion and repair, the storage layout upgrade and the audit
chronology repair live in PersistenceKit's schema-migrations target (Swift
`PersistenceKitSchemaMigrations`, Rust
`packages/kits/PersistenceKit/rust/schema-migrations/`), which the library does
not link.

*The upgrade admission.* Each entry point of that target takes an optional
`SchemaUpgradeAdmission` (Swift `admission: SchemaUpgradeAdmission?`, Rust
`admission: Option<&SchemaUpgradeAdmission>`), PersistenceKit's one admission
value, distinct from the admission open of B-35, and refuses a missing one with
`SchemaUpgradeNotAdmitted` (Rust `SchemaMigrationError::NotAdmitted`) before
any storage call, changing nothing (ADR 0215). The check is one public function of that target, Swift
`requireSchemaUpgradeAdmission(_:)` and Rust `require_schema_upgrade_admission`: it returns the admission or the
refusal. Every entry point calls it, and so does every kit's own upgrade routine that must refuse a missing admission
before its first storage call; no kit keeps its own copy (ADR 0283). Only one public function, in that target, mints
it; the type has no other public initializer in either port, so no code that
does not link the target can hold one. `mootx01 upgrade` mints one per estate
it upgrades, and an SDK developer's own install step may do the same. Every
kit's public upgrade routine (PersistenceKit's, LocusKit's, CorpusKit's and
GeniusLocusKit's) takes the admission as a parameter and passes it down to the
routines it calls, so no step runs without one.

*The admitted schema entry.* A kit's upgrade routine runs its ladder through
one public function of that target, over the `Storage` interface: Swift
`migrateSchema(of: any Storage, to: SchemaDeclaration, admission:)`, Rust
`migrate_schema(storage: &dyn Storage, schema: &SchemaDeclaration, admission)`.
It checks the admission first, then runs the ladder runner below on the
backend behind the storage: SQLite, PostgreSQL or InMemory. A storage that
wraps another (LocusKit's sync and sensitivity wrappers, or any conformer that
holds a base storage) forwards the call to its base, as it forwards
`hasNoTables()` (8.1.0), so a wrapped store upgrades the same way in both ports.
A conformer that provides no backend answers with a typed refusal
(`featureGated("migrateSchema")` / `FeatureGated`), changes nothing, and never
falls back to an unadmitted `migrate`. No kit downcasts a `Storage` to a backend
type to reach its ladder, and no kit declares a ladder trait or protocol of its
own (ADR 0213). The entry reaches the backend through
`Storage.schemaLadderBase()` / `Storage::schema_ladder_base()`, an opaque handle
with no public members whose protocol default is none; the SQLite, PostgreSQL
and InMemory storages return their own and a wrapper returns its base's.
Status: built in both ports in PersistenceKit's pk-schema-migrations-firewall
(d9c7dfd201), not yet on develop; each kit's firewall change calls it.

PersistenceKit records its own storage layout as ledger kit `persistence-kit-layout`:
a row in SQLite `_storagekit_migrations`, or the PostgreSQL `_storagekit_meta`
key `schema_version:persistence-kit-layout`. Version 1 means the audit table has
the backend's current column names (short on SQLite), `reason` and the backfilled
`physical_time`, `logical_count` and `node_id` columns. Chronological indexes
replace the packed ordering indexes (B-10). On SQLite, ledger `applied_at` values
are ISO-8601 TEXT. The separate `persistence-kit-audit` version tracks the
PostgreSQL audit conversion (B-10). InMemory has no storage layout row. No
release has shipped layout version 1, so every layout step, on both backends,
is the one storage layout hop from 0 to 1 (ADR 0205). Version 1 also means every
bookkeeping table exists: the hop creates `_storagekit_blobs` where it is absent
(`IF NOT EXISTS`), on both backends in both ports, so a store the upgrade stamps
current serves blob calls without creating a table at use (ADR 0211).

The ladder runner applies the declared ladder the same way on every durable
backend: SQLite in both ports, and PostgreSQL in both ports (Swift
`PostgreSQLBackend.open`, Rust `postgres::apply_schema`). Its callers are the
schema-migrations entry points above.
- **Before the ladder.** On a new store the bookkeeping tables and the audit
  table and its indices are created before the ladder. On an existing store
  the runner creates none of them: a store that lacks one is stamped below the
  current layout and is brought to it by the storage layout upgrade first. The
  legacy timestamp normalization of the ledger is an upgrade step (ADR 0203):
  it runs only in the audit chronology repair that `mootx01 upgrade` calls
  (below), never at open (PostgreSQL has none). The one exception is an audit-layout ladder open of a packed
  PostgreSQL audit table: it leaves that table to the ladder's hop, which
  creates its indices (B-10). No declared index is created here, and no user
  table is touched yet. The offline-upgrade attach
  `openExistingForUpgrade(schema:)` (B-27) skips the layout check.
- **Pending hops.** When the kit's stored version is below the declared one,
  a stored version inside the ladder with no hop starting at it is refused
  (`ladderHasHole`) before any declared table, trigger or index is created or
  changed, so the refusal precedes every user table DDL on every backend. The
  hops with `fromVersion >= stored` and `toVersion <= declared` then run in
  `fromVersion` order. With a pending hop, the declared tables and triggers
  below are created inside the first pending hop's transaction level.
- **Declared tables.** Once the pending-hop check has passed, every declared
  table and the append-only triggers are created, so an existing table keeps
  its layout until a hop changes it. With a pending hop, SQLite and PostgreSQL
  create them inside the first pending hop's transaction level (its
  BEGIN..COMMIT, or on SQLite its SAVEPOINT inside the owner's bracket), so a
  failed first hop leaves no new table. With no pending hop, they are created
  only on a new store or for a kit new to the store (above); an existing store
  at the kit's declared version gets no DDL, so a declared table missing there
  is not created (ADR 0216).
- **One transaction per hop.** A hop's operations and its version record
  commit together; a failed hop rolls back and reports `migrationFailed` /
  `MigrationFailed` for its target version, and earlier hops stay committed.
  After each hop commits, every backend registers that hop's resulting
  declarations, so a later failing hop leaves the registry matching the
  committed schema. The registered table layouts are the committed layouts
  after that hop; registration metadata (kit id, version, indices and
  migrations) is a separate surface, and on a PostgreSQL nil start it is the
  target schema's, as the PostgreSQL "Declarations the readers use" bullet
  states. On SQLite, a hop's registration, and the final full-declaration
  registration (K-674), prunes a table a `DropTable` names, both its declaration and its
  kit ownership, only when (a) the declaration being registered at that point
  does not itself declare that name (for a hop, the hop's resulting tables; for
  the final registration, the target declaration's tables) and (b) the
  registered declaration's owning kit is the migrating kit. A rollback of an
  enclosing transaction restores what a registration pruned (the transaction
  rule). A
  cross-kit `DropTable` physically drops the table, but the other kit's
  declaration and ownership stay in place, so a table of that name reads typed
  if it still exists or is recreated; a drop-and-recreate stays registered and
  typed (S-91). **Known divergence (BUG K-673):** the cross-kit `DropTable`
  success described in the sentence above is temporary current behaviour, not an
  approved contract. S-69 requires that a cross-kit `DropTable` be refused at
  registration with `constraintViolation`, before any SQL runs, on all six
  backends in both ports; that requirement is settled, and only its
  implementation is held as the future feature pk-declaration-merge-rule. Until
  that lands, the success stays in place. Registered
  tables seed that layout from the registry. For
  an unregistered declared table, SQLite and PostgreSQL seed from its final
  declaration restricted to columns physically present after table creation
  inside the first pending hop, before folding that hop's operations. This
  includes generated columns: a newly created table keeps its full declared
  layout, but reopening an older on-disk table does not register future-hop
  columns. The table declarations of a `migrate` whose first pending
  hop fails, or that is refused, are left as they were found (I-7a); where an
  earlier hop committed, they are left as the last committed hop left them.
  On PostgreSQL every statement error returns before COMMIT, so no hop
  commits after a failed statement (B-2c); a ROLLBACK that fails discards
  the connection.
- **Final stamp.** When the ladder ends below the declared version, or there
  is no ladder, the declared kit version is recorded unless already equal (a
  higher one was refused before the ladder). The storage layout stamp is separate. Only an open or migrate of a
  new store, or the storage layout upgrade (`upgradeStorageLayout(of:admission:)` / Rust
  `upgrade_storage_layout`), stamps `persistence-kit-layout`.
  It records 1 once the audit layout is current, including after the PostgreSQL
  packed-table conversion, and never lowers a higher version.
- **Declared indices, last.** After the ladder and the final stamp, every
  declared index is created `CREATE INDEX IF NOT EXISTS`, on a new store, for
  a kit new to the store, and in each run of the ladder runner that runs a
  hop. An open, `migrate` or `migrateSchema` of an existing store at the kit's
  declared version runs no index step at all, so it creates no index and
  never reaches a declared table that is missing there, on every backend in
  both ports: an index added to a declaration is a ladder hop in the declaring
  kit (ADR 0203, ADR 0204, ADR 0216, ADR 0219). This holds on SQLite and
  PostgreSQL in both ports. Status: on develop every open and migrate creates
  the declared indices, including an open at the current version. A partial
  index's predicate may name a column that a ladder hop adds. On a populated
  estate, an index newly added to a declaration does not exist while that
  run's hops run. `rebuildTable` recreates a table's declared indices inside
  its hop.
  The InMemory backend creates no SQL index; it registers each declared index
  in an internal equality index at the same points (every open and migrate,
  after the ladder, including an open at the current version) and on each
  `addIndex` / `dropIndex` hop, and skips an index on a table that does not
  exist. That equality index covers each table's primary-key columns, its
  unique-constraint columns and every column of every declared index
  (composite, partial and unique included, each column indexed on its own),
  holding Text and Uuid values (a Uuid as its uppercase text). InMemory does
  not enforce the uniqueness of a unique declared index.
- **Ladder end.** Every declaration a kit ships has a ladder that ends exactly
  at its declared version: no hops, or a highest `toVersion` equal to
  `version` (`SchemaDeclaration.ladderEndsAtDeclaredVersion` /
  `ladder_ends_at_declared_version`). A ladder that stopped below would let
  the final stamp record the declared version past operations that never
  ran. No runner checks this at open. Each kit's test asserts it for every
  declaration the kit ships, in both ports (Swift `SchemaLadderEndTests`,
  Rust `ladder_end_tests::every_ladder_ends_at_its_declared_version`), in
  ConvergenceKit, CorpusKit, GeniusLocusKit and its capsules, LocusKit,
  SynapseKit, QueueKit and ObserverSink.
- **Version keys.** PostgreSQL records the per-kit key
  `schema_version:<kitID>` and raises the global `schema_version` key to the
  maximum across kits.
- **Operations on PostgreSQL.** Both ports issue the same statements for each
  of the nine `SchemaOperation` cases, except for the text of some float
  defaults (below), pinned by the shared fixture
  `Tests/Conformance/postgres_migration_sql.tsv` (Swift
  `PostgreSQLMigrationSQLTests` on `PostgreSQLBackend.operationSQL`, Rust
  `postgres::migration_sql_tests` on `migration_operation_sql`).
  - `createTable` issues the append-only function, CREATE TABLE IF NOT
    EXISTS and the append-only triggers.
  - `dropTable`, `dropIndex` and `dropColumn` use IF EXISTS; `addIndex` and
    `addColumn` use IF NOT EXISTS (I-7b).
  - A column carries its declared default; only null, bool, int, bitmap,
    float and text defaults print, and any other default is NULL. A float
    prints the same text in both ports when its shortest form has a fraction
    and no exponent (`0.5`); otherwise the text differs (Rust `1`, Swift
    `1.0`) and the stored value does not. NaN and infinity are not valid
    literals in either port. No kit declares a float default.
  - A default reaches only tables created after it was declared: CREATE
    TABLE IF NOT EXISTS leaves an existing table's DDL alone, so a Rust
    PostgreSQL table created before 1.32.0 carries no DEFAULT, and an insert
    that omits such a column fails there.
  - `renameColumn` is a plain RENAME COLUMN (not idempotent on any backend).
  - `custom` runs its `postgresql` text when present, nothing otherwise.
  - `rebuildTable` sets every declared non-nullable column NOT NULL; an
    undeclared table is refused.
- **Rust PostgreSQL estates opened before 1.32.0 are not repaired.** The
  earlier Rust `apply_schema` recorded the declared version on every open
  without running a hop, so such an estate can be stamped current while
  missing the objects its hops add (and still holding columns they drop).
  Neither port probes or repairs them (decided 2026-10-06: correct going
  forward; a repair waits for a reported defect).
- **No stamped-incomplete repair (ADR 0204).** PersistenceKit has no probe
  for a stamped-incomplete estate and no ladder replay, on either backend in
  either port: `LadderColumn`, `ladderColumns(fromVersion:)`,
  `missingLadderColumns` and `replayLadder` (Rust `ladder_columns`,
  `missing_ladder_columns`, `replay_ladder`) are deleted with LocusKit's
  ledger repair, their one caller. A stamped-incomplete SQLite estate came
  only from development builds at LocusKit schema 11 to 18, which never
  shipped.
- **Declarations the readers use.** Each PostgreSQL storage keeps the
  declarations of every kit opened or migrated on it (a same-named table
  takes the newer declaration; tables a ladder drops leave), and a whole-row
  read selects the declared columns, `*` only for an undeclared table. A
  physical column no declaration carries is not read. A PostgreSQL storage with
  no registered declaration yet (a nil start) records, at each committed hop
  and at the final registration, the target schema's kit id, version, indices
  and migrations; the table layouts are the committed ones after each hop
  (I-7, S-89). The ledger version still reports the last committed hop; the
  registered declaration version is a different surface. A storage whose
  registration is not nil keeps the first declaration's kit id and version
  (S-91). Read-only registration (`openExisting(schema:)` and `open_existing`,
  B-27) adds a kit's declarations under each backend's own registration rule,
  on every backend in both ports, without DDL or a write. Swift
  `PostgreSQLBackend.mergedDeclarations`, Rust `merge_declarations` and
  `declared_select_list`.
- **One opener at a time (I-9a).** Both PostgreSQL ports run table
  creation and the ladder under the estate-open advisory lock, key
  `0x6D6F6F746F70656E` in both ports, so two processes opening one estate at
  once, from either port, serialise: the second waits, then finds the hops
  applied and the version recorded, and runs nothing.
- **Gate.** The nine-operation conformance group (Swift
  `nineOperationLadderFixtures`, Rust `nine_operation_ladder_fixtures`) runs
  one hop carrying every case on InMemory, SQLite and PostgreSQL. InMemory
  applies rename, index, custom and rebuild as no-ops, since it keeps
  declarations, not DDL. The short-ladder group gates the final stamp and the
  multi-kit read group the kept declarations, on every backend. Rust
  PostgreSQL live cases cover the hole refusal, a failed hop's rollback and an
  undeclared column (`tests/postgres_storage_parity/`).

**I-7a (a ledger row follows its kit's rename):** a kit's schema-version
row is keyed by its `kitID`. When a kit changes its id, the row must move
with it, or `open`/`migrate` under the new id reads version 0 and replays
the kit's ladder from the start on a populated estate.
`renameSchemaKit(from:to:)` moves the row in one step, keeping its version
and its applied-at instant. Both IDs are checked first against the kit-ID rule
of I-21: an `oldKitID` or `newKitID` that is not valid throws
`constraintViolation` before the ledger is read, so an invalid ID is never
reported as `noRow` or `conflict`, even when the ledger is absent or the two IDs
are equal. Which of two invalid IDs is named is not part of the contract. It returns `renamed(version:)` when a row under
the old id moved, `noRow` when no row exists under the old id (nothing
changes), and `conflict(oldVersion:newVersion:)` when rows exist under both
ids (nothing changes; the caller decides). The operation never creates a
version and never runs a migration step. All three backends implement it:
SQLite rewrites the `_storagekit_migrations` row, PostgreSQL rewrites the
`schema_version:<kitID>` key of `_storagekit_meta`, InMemory rekeys its
per-kit map. The kit's registered table declarations follow the rename as well: on SQLite, a `renamed` outcome moves the in-memory table-declaration ownership of every table registered under the old id to the new id as soon as the ledger update succeeds, so a later `migrate` under the new id owns and replaces them, and a rolled-back rename leaves them under the old id (S-23). The same undo log restores the declarations a `migrate` inside a rolled-back transaction replaced, created or pruned, in reverse write order (S-50, the transaction rule). A `migrate` that is refused, or whose first pending hop fails, leaves the table declarations and kit ownership it found, on SQLite, PostgreSQL and InMemory in both ports (S-59). SQLite and PostgreSQL create the declared tables and triggers inside the first pending hop's transaction level, so a failed first hop leaves no new table (S-88). Where an earlier hop of the call has committed before a later hop fails, the declarations are those the last committed hop left, on every backend in both ports (S-89): SQLite and PostgreSQL register each hop's resulting declarations when that hop commits, and InMemory restores the state from the start of the failing hop. The per-hop prune test and the PostgreSQL nil-start metadata are stated in I-7 and the PostgreSQL "Declarations the readers use" bullet (S-91). SQLite and PostgreSQL register the full declared schema only after the ladder, DDL and indices succeed. InMemory refuses a ladder hole before it changes any state. When the call's first pending hop fails, InMemory restores the state it held at entry to the call, so the tables the call created before that hop are removed with it. This holds outside a transaction, and when the owner catches the failure inside a transaction and then commits. The first consumer is GeniusLocusKit's 1.4→1.5 capsule
(GENIUSLOCUSKIT_SPEC I-24), which carries the SynapseKit rename into every
populated estate.

**I-7b (column steps are idempotent):** `addColumn` and `dropColumn`
migration operations are idempotent on every backend: a column already
present is not added again, and a column already absent is not dropped
again; neither case is an error. The rule exists because the fresh-store
path creates every table at the latest layout and then replays the ladder
from version 0, and because a migration capsule replays a kit's ladder on
estates that may already carry the step. SQLite probes `PRAGMA table_info`
before either statement; PostgreSQL emits `ADD COLUMN IF NOT EXISTS` and
`DROP COLUMN IF EXISTS`; InMemory adds or removes the column on its
declaration and rows. **Backfill:** when `addColumn` adds a column that is
not already declared, an existing row reads the following after the hop on
SQLite, and InMemory matches it in both ports. (a) A NOT NULL column whose
default is a Bool, Int, Bitmap, Float, Text, Uuid or Hlc value reads that
default. (b) A nullable column reads NULL, with or without a default; the
default is ignored. (c) A NOT NULL column with no default, or with a default
of any other kind (Null, Blob, Json, Fingerprint, Array), fails the hop with
`MigrationFailed` naming the hop's `toVersion` when the table has at least one
row; the column is not declared and the schema version stays at the last
committed hop. On an empty table the same column succeeds and is declared. InMemory represents NULL as an
absent key, as it does for every omitted column, so a NULL row reads as an
absent key and never as the declared default. A Timestamp default is treated
as no default on InMemory in both ports, so it falls under (c). Swift SQLite
renders a Timestamp default as ISO text, and Rust SQLite renders it as NULL;
that divergence is open and is not changed by this rule. The backfill applies
only to `addColumn` of a column not already declared, and a present column
touches no row. A missing table is still an `InvalidQuery`, unwrapped. InMemory
applies no default on insert. A failing InMemory hop keeps none of its
operations: the state is restored as I-7a states (S-59). The first `dropColumn` consumer is CorpusKit's
checkpoint schema v4, which GeniusLocusKit's 1.5→1.6 capsule replays on
populated estates (GENIUSLOCUSKIT_SPEC I-25).

**I-8 (no Bool stored property on entities):** PersistenceKit stores
boolean *columns* (`ColumnType.bool`, `TypedValue.bool`) for backends,
but the substrate's entity types carry boolean state in `Int64` bitmap
fields, queried through the bitmap predicate family
(`bitmaskAll`/`bitmaskAny`/`bitmaskNone`/`bitwiseEq`). The bitmap
operators exist precisely so entity booleans never need a dedicated
stored column.

**I-9 (estate-scoped):** one `EstateConfiguration` opens one `Storage`
instance for one estate. A PostgreSQL pool is per-estate, fixed-size,
with an explicit maximum and no auto-resize (Q6).

**I-9a (PostgreSQL: one database is one estate; both ports):** a
PostgreSQL estate is one database, as a SQLite estate is one file. The
connection string in `BackendConfiguration.postgresql` names the estate;
nothing else does.
- The estate's tables live in one fixed schema, `moot` (Swift
  `PostgreSQLStorage.estateSchemaName`, Rust `ESTATE_SCHEMA_NAME`). The
  name carries no estate ID. No estate ID is stored in or derived from the
  database: the PostgreSQL backend does not read
  `EstateConfiguration.estateID` / `estate_id`. Every open of the same
  database reaches the same data, whatever estate ID the caller passes.
- The connection string is a `postgres://` or `postgresql://` URL. Its user
  name and password are percent-decoded before they reach the server, so a
  password holding `@`, `:` or `/` is written percent-encoded. A string the
  parser refuses throws an error that names the problem, never the string:
  the URL carries the password. The error is one kind in both ports, raised
  at open before any connection is attempted: Swift
  `StorageError.invalidConfiguration(reason:)`, Rust
  `StorageError::InvalidConfiguration { reason }`, with the reason
  `invalid connection string: <reason>`. A connection string is part of the
  `EstateConfiguration`, so a refused one is a bad configuration, not a bad
  query and not a driver failure. Each port has a test over the same three
  refused URLs, asserting that kind and that reason shape, and a
  live test authenticating with a percent-encoded `@`, `:` and `/` password
  (Swift `PostgreSQLConnectionStringTests`, Rust
  `tests/postgres_connection_string.rs`).
- PersistenceKit owns the redaction of the connection string, because the
  string is its configuration. Every error the PostgreSQL backend returns,
  at open and after, carries `[REDACTED]` in place of the whole connection
  string and in place of its password in every form: as written,
  percent-decoded or percent-encoded, whether the password is URL userinfo, a
  URL query `password` or a key=value `password`. The redactor is public in
  both ports (Rust `redact_postgres_secrets(text, connection_string)`, Swift
  `redactPostgresSecrets(_:connectionString:)`); AriaMcpKit keeps no
  redactor and no forwarder of its own, and the shared redaction
  vectors move with it, so both ports redact the same text
  the same way. A kit above PersistenceKit that prints a PostgreSQL error
  takes no secret and no redaction seam: the error it holds is already
  redacted. A host that prints its own text built from the connection string
  calls PersistenceKit's redactor. The configuration's Debug output (Rust) and
  description (Swift) name only the host, never the string. A failed connect
  reports the server's message when the server sent one, and both ports withhold
  the message of SQLSTATE class 22 or 23, as for any other server error, because
  it can quote row values. Otherwise it reports the cause: Swift gives the
  `PSQLError` code and its underlying error (any other error as its
  description), Rust gives the error and its source chain. The text is redacted
  before it is returned.
- The pool creates `moot` on its first connection, before any connection
  is handed out, if it is absent: it checks `pg_namespace` first and
  tolerates a concurrent creator (SQLSTATE 23505 or 42P06 from `CREATE
  SCHEMA IF NOT EXISTS`). `open(schema:)` / `apply_schema` does not create
  it.
- `open(schema:)` (Swift) / `apply_schema` (Rust) creates the tables and
  runs the ladder under a database-scoped session advisory lock with key
  `0x6D6F6F746F70656E` (ASCII "mootopen"), the same key in both ports
  (Swift `PostgreSQLBackend.estateOpenLockKey`, Rust `ESTATE_OPEN_LOCK_KEY`,
  each pinned by a unit test). Concurrent opens of one database, from either
  port, serialise: concurrent `CREATE ... IF NOT EXISTS` and `CREATE OR
  REPLACE FUNCTION` of the same names race on the catalog, and two ladder
  runners would apply the same hop. A session lock, not a transaction lock,
  because the ladder commits each hop in its own transaction. Two opens of
  one database at the same time both succeed and leave one `moot` schema;
  each port has a concurrent-open test (Swift
  `concurrentOpensOfOneDatabaseAllSucceedOnOneSchema`, Rust
  `postgres_concurrent_opens_share_one_estate_schema`) in which every opener's
  row reads back from `moot`. The concurrent-creator tolerance (23505 and
  42P06 only) is pinned without a server in each port (Swift
  `concurrentSchemaCreationToleratesOnly23505And42P06`, Rust
  `concurrent_schema_creation_tolerates_only_23505_and_42p06`), as are the two
  schema names (Swift `estateAndArchiveSchemaNamesAreFixed`, Rust
  `estate_and_archive_schema_names_are_fixed`).
- Every pooled connection pins `search_path` to `"moot", public`. `public`
  stays on the path so extensions installed there resolve.
- Debris: a schema named `pk_<...>` is left by opens of earlier versions,
  which kept one schema per estate ID. Opens neither read, adopt nor delete
  such a schema. The archive step, in the schema-migrations target (Swift
  `PersistenceKitSchemaMigrations`, Rust `persistence_kit_schema_migrations`), moves their relations into the archive
  schema `moot_archive` in the same database (Swift
  `PostgreSQLStorage.archiveSchemaName`, Rust `ARCHIVE_SCHEMA_NAME`) and
  deletes nothing, so their contents stay recoverable. The step is internal
  to that target in both ports (ADR 0210): the storage layout upgrade on a
  PostgreSQL store runs it (§ Storage layout upgrade), and it has no public
  entry of its own. The archive schema name and the manifest table name stay
  public constants, because `mootx01 upgrade` names them in its output, and so
  does the estate schema name. Both ports behave identically:
  - Schemas: names matching exactly `pk_` followed by 32 hex digits, or by
    8-4-4-4-12 hex digits with hyphens. Hex is either case; the `pk_` prefix
    is case-sensitive. `pk_foo`, `moot`, `moot_archive` and `PK_<hex>` are
    never touched.
  - Relations: every relation of such a schema of kind table, partitioned
    table, view, materialized view, sequence, foreign table, index or
    partitioned index. Indexes and triggers move with their table; a sequence
    owned by a table or an identity column moves with it; each partition moves
    on its own. Functions, types and domains stay in the source schema, and
    triggers keep calling them there. The source schema is left in place,
    emptied of relations.
  - Names: each relation is renamed to `a_` followed by the lowercase hex MD5
    of `<schema>.<name>` (34 characters, under PostgreSQL's 63-byte limit).
    A candidate is taken when `moot_archive` or the source schema already has
    a relation or a type of that name; `pg_class` and `pg_type` are both
    checked, and a candidate is also taken when a type named `_` followed by
    the candidate exists, because a table's row type and its array type
    (`_<name>`) move with it and must not meet a type already in
    `moot_archive`. If the base name is taken,
    `_2`, `_3`, ... is appended, first free. An earlier archive is never
    overwritten.
  - Manifest: each moved relation gets a row in
    `moot_archive._moot_archive_manifest`: `archived_name` TEXT PRIMARY KEY,
    `source_schema` TEXT NOT NULL, `source_name` TEXT NOT NULL, `relkind` TEXT
    NOT NULL.
  - Atomicity: one transaction on one pooled connection. The connection takes
    the estate-open advisory lock (key `0x6D6F6F746F70656E`) before `BEGIN`,
    which excludes a concurrent open, and releases it after `COMMIT` or
    `ROLLBACK`. Any failure rolls back and nothing has moved. If the unlock
    itself fails, the connection is discarded, as open does.
  - Result: one `ArchivedRelation` per relation moved, indexes and owned
    sequences included, sorted by source schema then source name in the byte
    order of their UTF-8 encoding. With no debris it returns an empty list and
    creates neither `moot_archive` nor the manifest. A second call finds
    nothing to move and changes nothing.
  The helper needs no prior open or migrate. Only the helper creates or
  writes `moot_archive`; open, migrate and the row paths never read it.
- Tests: each PostgreSQL test runs in its own database, created from the
  base URL in the test variable by replacing only the database name
  (userinfo and query string kept). Swift's trait queues cleanup on one
  process-wide background dropper without awaiting the DROP, with up to 32
  concurrent DROPs so they can share forced checkpoints; `dropAll` awaits
  storage closure first. A database whose drop has not finished when the process
  exits is left for a later process's first-use sweep, which queues a
  best-effort DROP only once its pid is confirmed dead. Names are
  `moot_test_<pid>_<16 hex>`; the first create queues a dead-pid sweep on that
  dropper, excluding this process, live or unqueryable pids and names without a
  pid (§ 3). Direct Swift `drop` awaits its DROP. Rust
  names databases `moot_test_<pid>_<32 hex>`; `Drop` queues cleanup without
  waiting on one process-wide pool of 8 workers, each reusing one admin
  connection for its current base URL and discarding it on error. CREATE DATABASE
  draws an admin connection from a process-wide pool keyed by base URL, with at
  most 4 idle connections per URL, and retries once on a fresh connection if a
  reused one fails. First create queues a dead-pid sweep on that pool (§ 3),
  including both ports' pid-qualified names, excluding this process, live or
  unqueryable pids and names without a pid. Both ports confirm a pid dead only
  when `kill(pid, 0)` fails with `ESRCH`. Cleanup unfinished at process exit
  is left for a later process's sweep under that rule; failures print
  debug-form causes.
  Each port's backend-conformance run uses one database, resetting its
  non-system schemas other than `public` before each factory call for an empty estate. The gate, in
  each port: open a fresh database with estate ID A, write a row, close;
  reopen the same database with a newly minted estate ID B and read the row
  back unchanged; the tables are in `moot` and no `pk_%` schema exists.

**I-11 (cache transparency):** when `EstateConfiguration.cacheConfig` is
enabled, each backend's `rowStore` accessor returns a `CachingRowStore`
decorator wrapping the backing `RowStore`. The decorator is fully
transparent: consumers call the same `RowStore` protocol, receive
identical results, and need not know the cache exists. When
`cacheConfig` is disabled (the default, `.disabled`), no decorator is
created, no observer is subscribed, no memory is allocated: behavior
is identical to pre-cache PersistenceKit.

**I-12 (sensitivity gate, fail-closed):** the cache reads the
`provenance` column from each `StorageRow` and decodes sensitivity as
`(provenance >> 4) & 0x7`. Rows at or above the configured
`sensitivityThreshold` are not cached. Rows at Secret level (raw 3)
are never cached regardless of threshold: `EstateCacheConfig` clamps
the threshold to ≤2 at construction. If the `provenance` column is
absent (table does not carry it), the row caches normally. If the
column is present but unparseable, the row does not cache (fail
closed), mirroring the `adjectives.rs` `from_raw` precedent.

**I-13 (cache is PersistenceKit-internal):** the cache lives entirely
inside PersistenceKit. No consumer kit constructs, configures, or
references caching types directly. Consumers receive `any Storage` via
dependency injection (I-1) and get caching automatically if the
underlying backend's `EstateConfiguration` has it enabled.

**I-14 (cross-port parity):** the Rust version (`persistence-kit`) mirrors
the value model, predicate algebra, schema declaration, and the four
trait contracts case-for-case. All three backends ship in both ports,
InMemory, SQLite (`rusqlite` 0.44 with features `cache`,
`sqlcipher`, `limits` and `modern_sqlite`: the vendored SQLCipher 4.21.0 build, the same release
as the Swift port, with OpenSSL libcrypto), and PostgreSQL (sync `postgres`
crate), and both ports implement the transaction surface. The
vector-storage accommodation fixtures (I-1a) run in both ports against
all three backends. The one port adaptation: Swift's `transaction<T>` returns a
generic value, while Rust's must stay object-safe (`dyn Storage`), so the
Rust block returns `StorageResult<()>` (Ok commits, Err rolls back) and
surfaces results through its own captured environment. Observable
conformance results match across ports (C-8), not byte-identical DBs.

**I-20 (novel-token tagger choice, fixed at creation):** `EstateConfiguration`
carries a `novelTokenTagger: NovelTokenTaggerChoice` field (`.hmm` default)
that selects which novel-token tagger the estate uses for content classification.
This choice is fixed at estate creation time; change-after-creation and
re-tagging migration are v1.1 features.

`.hmm` selects the deterministic HMM/Viterbi tagger: the cross-platform
baseline, byte-identical Swift↔Rust. `.nlTagger` selects Apple's
`NLTagger` with `.lexicalClass` (Apple platforms only, advanced opt-in).
`NlTagger` is an **invalid** active selection on Rust; `EstateConfiguration::new_with_tagger`
returns `StorageError::InvalidConfiguration` when called with `NlTagger` on Rust.

Federation constraint (v1.1 enforcement): an `nlTagger` estate cannot be
safely federated with an `hmm` estate without full content re-tagging.
This constraint is documented here; enforcement (refusing to sync incompatible
estates) is out of scope for v1.0 and will be added in v1.1.

`NovelTokenTaggerChoice` is defined independently in PersistenceKit (configuration
concern) and LatticeLib (tagger-dispatch concern) as identical two-case enums.
The topology boundary (PersistenceKit upstream of LatticeLib) requires separate
declarations; consumers bridge them with a trivial switch at the GLK/NeuronKit
boundary when calling LatticeLib tagging APIs with the estate's choice.

**I-22 (residency hint and admission bound, the storage-residency rule):** `EstateConfiguration` carries one field that governs index caching, the residency hint. The admission bound on resident index memory is not a field of it: it is the process-wide cap of I-22a.

`residencyHint: ResidencyHint` defaults to `.ramResident`. The `.ramResident` case caches all indexes in the process heap between queries for minimum query latency. The `.diskBacked` case loads computed indexes on demand from the durable store and discards them after use, relying on the OS page cache for warm reads. The hint is advisory; kits interpret it independently for their own index structures. PersistenceKit defines the enum and the field; it does not enforce or interpret the hint.

`EstateConfiguration` carries no resident-memory cap: there is no per-estate cap. The one cap is the process-wide `ResidentMemoryLedger` of I-22a. `ResidentIndexBudget` is the type of that cap, with three cases: `.systemFraction(f)` (a fraction of physical RAM, clamped to (0, 1]), `.bytes(N)` for an explicit absolute ceiling, and `.unbounded` for no cap. When physical RAM cannot be detected, `.systemFraction` resolves to no ceiling; `.bytes(N)` is still honoured in that case.

**I-22a (one process-wide resident memory ledger):** a process holds one `ResidentMemoryLedger`, `ResidentMemoryLedger.shared` / `ResidentMemoryLedger::shared()`, with one cap for the whole process: stores that charge it cannot together hold more than that cap, however many estates are open. The cap is a `ResidentIndexBudget` resolved against physical memory by the same rule as `resolveCeiling` / `ceiling_bytes`; the shared ledger starts at `.systemFraction(0.25)` and a host replaces it with `configure(budget:physicalMemoryBytes:)`. Charges are keyed by `(owner, key)`, where the owner is unique per store in the process and the key is unique within the owner; owners and keys compare by their UTF-8 bytes in both ports. `reserve` admits a charge when no cap applies or when the total of every other charge plus this one is at most the cap (a total that overflows the integer type exceeds any cap); a charge already held under the same key is replaced, not added to. A refused `reserve` changes nothing and increments the refusal count. `release` credits one key and `releaseAll` every key of one owner; releasing a key that holds nothing does nothing. Lowering the cap below the live total keeps the live charges and admits a charge only if it brings the total within the cap, so a zero-byte charge under a new key is refused. A negative Swift byte count charges zero, matching the Rust `u64`. Reported totals saturate at the integer maximum. Check and charge happen under one lock, so concurrent reserves never admit past the cap. PersistenceKit owns the ledger and charges nothing itself. Two stores charge it: SynapseKit's `VectorStore`, one charge per per-model float index, and CorpusKit's `InvertedIndexStore`, one charge per store under the key `bm25` for its resident BM25 index (CORPUSKIT_SPEC I-23a). A refused charge leaves the holder non-resident: it holds nothing in heap for that index, answers from its durable tables with correct results, reports no error, and the ledger counts the refusal.

**I-21 (SQL-identifier validation on all write paths, CAND-047, R-85):** every
caller-supplied column name that reaches a dynamically-constructed SQL string,
and every name the schema declares (table, column and index), MUST be validated against the
safe-identifier charset `[A-Za-z_][A-Za-z0-9_]*` before interpolation. The
column check applies to INSERT column lists, UPDATE SET clauses, ON CONFLICT
column lists, and projected-read column lists. The charset is ASCII only: the
first Unicode scalar MUST be in `[A-Za-z_]`, every further scalar MUST be in
`[A-Za-z0-9_]`, and the empty string is refused. A name outside this charset is
rejected with `StorageError.invalidIdentifier` before any SQL is built. Double-
quoting alone is insufficient protection: a name containing `"` can escape the
delimiter and alter the query. This invariant holds for all three backends
(SQLite, PostgreSQL, InMemory). The validation function is the single shared
seam `validate_sql_identifier` (Rust) / `validateSQLIdentifier` (Swift); no
per-backend fork and no per-surface copy is permitted (SECFIX-WS2-PK CAND-047,
landed 2026-06-28).

Declared names are checked at registration, not at each SQL site (R-85).
`validate_table_names` (Rust) / `validateTableNames` (Swift) walks a schema
declaration in order: each `tables[i]` name and each of its column names, then
each `indices[i]` name, its table and the columns it lists, then each migration's
operations in array order. Each operation's table, column, index and rename
names are checked as the operation carries them. `dropIndex` is checked by its
index name, and `custom` carries opaque SQL and is not checked. The walk stops at
the first name that fails, and that name is the error payload. Every registration
entry runs this check first, before any SQL runs and before any state is merged:
`open(schema:)`, `openExisting(schema:)` / `open_existing` and `migrate(to:)` on
all three backends in both ports.
The kit ID is checked next, by the same entries and after the name walk, so a
declaration with an invalid table, column or index name throws `invalidIdentifier`
whatever its kit ID. A valid kit ID is non-empty, and every byte of its UTF-8
form is in `0x21` through `0x7E` inclusive: printable ASCII with no space. The
check normalizes nothing. It does not trim whitespace, fold Unicode or change
`String` equality, so a non-ASCII spelling, including a decomposed form of a
precomposed one, is refused rather than mapped to an ASCII ID. Kit IDs are not SQL
identifiers, so punctuation, including `!` and `~`, is valid. An invalid kit ID
throws `constraintViolation` before any ledger lookup, DDL, registration or write
admission. `validateTableNames` / `validate_table_names` runs the name walk and then
this check, so it throws `constraintViolation` for an invalid kit ID once the walk
has passed. The helper that holds the rule is package-internal in Swift and
crate-internal in Rust; it is not public API. A refused call leaves nothing
behind: no table is created, the stored schema version is unchanged, and backend
state is unchanged. The ledger, declarations, kit ownership, rows and notifications
are unchanged by a refused kit ID. The row-store cache follows B-13 and B-14 as for
any failed call, and this statement does not change that. Each SQL site that uses a declared table, column or index
name quotes it through the identifier quoter (I-21a). The row sites (insert,
upsert, update and queryProjected) also re-validate the table name and the column
names before they build SQL, so a name that reaches them without passing
registration is still refused.

**I-21a (quotes are doubled by scalar):** where a backend writes text that
can hold a quote into SQL as a quoted string literal (a text value in
`literalSQL()` / `literal_sql`, a text column default, a file path in
`VACUUM INTO` or `ATTACH`, a row-crypto key identifier), it wraps the text
in `'` and doubles every quote **Unicode scalar** in it. A quote followed by
a combining mark (`'` + U+0301) is doubled like any other: SQLite and
PostgreSQL read bytes, so a quote left single would close the literal early.
Declared table, column and index names are checked at registration (R-85), and
the column names that row, predicate, ORDER BY and dataset SQL interpolate are
checked under I-21, before that SQL is built. A checked name holds no quote, so
the identifier quoter wraps it in `"` and its doubling changes nothing; a name
that holds a quote is refused, never doubled. The DDL emitters quote every
declared name through the same quoter: the CREATE TABLE column, primary-key and
unique lists, the CREATE INDEX name and column lists, ADD, DROP and RENAME
COLUMN, and the PostgreSQL schema name that the pool quotes. No DDL site wraps a
declared name in `"` by hand. I-21 and I-21a agree: every declared table, column
and index name is validated at registration (I-21, R-85) and quoted through the
identifier quoter at every DDL site (I-21a), the partial-index predicate column
included.

Each port has one public quoter and every doubling site goes through it:
Swift `SQLQuoting.stringLiteral(_:)` / `SQLQuoting.identifier(_:)`, which
walk `unicodeScalars` (`String.replacingOccurrences` compares `Character`s
and misses that quote), and Rust `quote_string_literal` / `quote_identifier`
(module `sql_quoting`, re-exported at the crate root), which walk `char`s.
The quoter is public so kits and apps above PersistenceKit that write their
own SQL use it instead of carrying a copy; it quotes, it does not validate
(a row, predicate or dataset column name goes through I-21, and a declared table, column or index name through I-21 and R-85).
For the same input both ports return the same bytes: the same eleven
string-literal and ten identifier vectors are asserted byte for byte
(`SQLQuotingTests`, `quote_scalar_doubling_tests`). Both ports also test six
values through the literal rendering, a literal predicate and a text column
default on SQLite and PostgreSQL (`QuoteScalarDoublingTests` and
`PostgreSQLQuoteScalarDoublingTests`, `quote_scalar_doubling_tests`); the
key identifier, `VACUUM INTO` and `ATTACH` cases are Swift-only, as those
sites are. The `openExisting` table name is not a doubling case: a quote in it
is refused under I-21 before `PRAGMA table_xinfo` runs
(`QuoteScalarDoublingTests`).

**I-29 (SQLite DB file symlink refusal):** the SQLite backend MUST
refuse to open a database at a path that resolves to a symbolic link (checked
via `lstat`/`symlink_metadata` before the open, which goes through the SQLite open entry point of B-12, "The SQLite open entry point": `SQLiteOpen.sqliteOpenV2` in Swift, `sqlite_open_v2` in Rust).
The rule covers the admission open of B-35 as well
(`SQLiteStorage.admit`, Rust `SqliteStorage::admit`): both refuse a symbolic
link at the estate path before opening anything.
A pre-planted symlink at the DB path can redirect all SQLite writes to an
arbitrary file; the refusal closes this attack surface. New database files
created by the backend MUST be written with owner-only permissions (0600 on
Unix) so that other OS users cannot read the estate. Apple Data Protection
(`.completeUntilFirstUserAuthentication`) applies after ordinary open or writable
activation, not on admission or frozen activation (B-35). It is an orthogonal
at-rest encryption layer (SECFIX-WS2-PK CAND-052, landed
2026-06-28).

**I-30 (a SQLite close changes only the file it opened):** closing or releasing
a SQLite storage or shard (Swift `close()` or deinit, Rust `close()` or drop,
after a failed bulk-write restore too) changes only the database file that
storage opened. When its path no longer names that file, the close runs no
checkpoint, deletes no `-wal` and unlinks no `-shm`, so a replacement at the
path, with its sidecars and committed rows, is left as it is. PersistenceKit
adds no identity record and no API for this: the check is SQLite's own. On Unix
the pager checks the file before the close checkpoint (`databaseIsUnmoved`),
and the file counts as moved when its path no longer `stat`s or names another
inode (`fileHasMoved`); no device number is compared, since a rename cannot
cross devices and a copy makes a new inode. With the file moved, the
write-ahead log is closed with no checkpoint, so neither sidecar is deleted.
SQLite skips that check for a pager of zero pages; every storage and shard
PersistenceKit opens has page 1 once created or activated (`journal_mode=WAL`
writes it), so its close never takes that path; an admitted storage that was
never activated runs no checkpoint at close at all (B-35). On Windows SQLite
opens its files without delete sharing, so the operating system refuses a
rename over, or deletion of, a file the storage holds open. That refusal covers
only those files. A replacement that stops partway, with some files moved and
the rest refused, is reached by no test on any platform: while the storage is
open, the first move is already refused. PersistenceKit promises nothing about
such a partial replacement; the caller duty below is what prevents it.
- The guarantee covers a replacement finished before the close starts.
  PersistenceKit does not serialize a caller's replacement against a close in
  any process: a rename or copy onto the path takes no SQLite lock, so no check
  inside the close can cover a replacement made between SQLite's identity check
  and its sidecar unlink. The caller moves or copies nothing onto a store's
  path while any process holds a PersistenceKit storage open on it. Close
  first, then replace; or open the replacement at a new path.
- PersistenceKit itself replaces no file at an estate path: the creation
  obligations of B-35 publish an aside with a no-replace link, which never
  replaces an existing file.
- On Windows no close of a storage whose open files were replaced is reachable:
  the replacement of a file the storage holds open is refused, so both stores
  stay whole and the open storage still reads its own file.

**I-23 (dataset table naming):** each dataset's backing table is named
`ds_<uuid-no-hyphens>` (all lowercase hex). The `ds_` prefix provides
a letter first character; the 32 hex digits are all alphanumeric. The
result is a valid SQL identifier on every backend. Table names are generated
internally by `datasetTableName(_:)` / `dataset_table_name`; they are never
user-supplied. The generated name is valid by construction (`ds_` then 32
lowercase hex digits) and is not passed through `validateSQLIdentifier`; it is
quoted through the identifier quoter like any other table name under R-85
(MX-TAB-1).

**I-24 (dataset column identifier validation, fail-closed):** every
user-supplied column name (from `moot_file_dataset` and CSV headers)
MUST pass `validateSQLIdentifier` / `validate_sql_identifier`
against `[A-Za-z_][A-Za-z0-9_]*` before any DDL or DML is constructed.
An invalid name rejects the entire `createDataset` or `appendRows`
operation with `StorageError.invalidIdentifier`; there is no
sanitize-and-continue path. This is the same validation rule as I-21
applied at the dataset surface, through the same seam: the dataset store has
no validator of its own and calls `validateSQLIdentifier` /
`validate_sql_identifier` directly. Each port has one SQL identifier validator.

**I-25 (dataset BINARY collation discipline):** TEXT column ordering
(`ORDER BY`) and distinct-count in dataset queries use byte order:
SQLite BINARY collation (the default; dataset DDL never overrides
collation). This locks parity between backends and across Swift/Rust legs
so the conformance harness can verify identical results with non-ASCII
fixture strings. Locale-aware ordering for dataset columns is out of scope
for v1.

**I-26 (dataset PK pre-sort):** when `DatasetSchema.primaryKeyColumn`
is non-nil, `appendRows` pre-sorts the supplied rows ascending by that
column's value before insertion, so SQLite rowid assignment tracks key
order. When the PK column is nil, the backend uses its synthetic key
(SQLite rowid; PostgreSQL `bigint generated always as identity`) and no
pre-sort applies.

The pre-sort uses the **dataset sort order**, a total order over
`TypedValue` that is identical in both ports and every backend (Swift
`datasetSortCompare` in PersistenceKit core, Rust `dataset_sort_cmp` in
`dataset_store.rs`). The InMemory backend also uses it for dataset
`queryRows` ORDER BY, for `columnStats` `min` / `max`, and for RowStore
`query` ORDER BY (B-4). SQLite and PostgreSQL run
`queryRows` ORDER BY and `columnStats` in SQL, with the database's own
ordering, which this rule does not govern. PostgreSQL RowStore `query` ORDER BY
and range predicates on declared text use stored-byte order under B-4.
1. NULL sorts first.
2. Values of different types order by type rank: the `TypedValue`
   declaration order, with int and float sharing one numeric rank:
   null, bool, int|float, bitmap, text, blob, uuid, timestamp, json, hlc,
   fingerprint, array.
3. Within a rank:
   - Numbers compare by exact value across int and float, with no lossy
     int-to-float cast. NaN sorts after every number, +inf included. NaNs
     order among themselves by their 64-bit pattern read as an unsigned
     integer. Numbers of equal value order the int first, then -0.0, then
     any other float.
   - bool: false before true. bitmap: as a signed 64-bit integer.
   - text: UTF-8 byte order (I-25). blob and json: byte order. uuid: its
     16 bytes in order.
   - timestamp: by instant. Rust compares the `i64`; Swift compares the
     reference-date interval by the float rule, so even a NaN date keeps the
     order total.
   - hlc: (physical time, logical count, node id). fingerprint: block0 to
     block3 as unsigned 64-bit integers.
   - array: element by element in this order, then the shorter array first.

Two values compare equal only when they are the same value. The order
therefore does not depend on the input order or on the sort algorithm, and
Rust's `sort_by` never panics on it. The InMemory dataset predicates
(`eq`, `neq`, `lt`, `lte`, `gt`, `gte`) are not the sort. A comparison
with NULL is UNKNOWN and matches no row (I-5). Between two non-null values
the InMemory predicates follow one numeric rule in both ports, as SQLite
does (S-261). An int and a float compare by exact
numeric value: the int is compared with the float's truncation first, so an
int beyond 2^53 keeps its low bits, and a float with a fraction lies between
its neighbouring integers. An int and a float of equal value satisfy `eq`,
`lte` and `gte`. Infinities order beyond every int. A scalar NaN on either
side is NULL: `eq`, `neq`, `lt`, `lte`, `gt` and `gte` against it are UNKNOWN
and match no row. In `in`, a NaN column is UNKNOWN for a non-empty list, a
NaN or NULL member is UNKNOWN unless another member matches, and a matching
member makes it TRUE even beside an UNKNOWN member. An empty `in` list is
FALSE for every value, NULL and NaN included. The numeric rule covers scalar
Int and Float only: a NaN nested inside an array is not NULL, and array
elements and the upsert conflict search keep their stored-value comparison,
where an int and a float stay separate.

For other pairs the ports keep the behaviour set out here. This rule does not
change that behaviour and does not claim parity for it. Rust dataset predicates:
`eq` holds only for two values of the same type and value;
`lt` and `gt` order two texts (byte
order), two uuids (by their hyphenated text) and two timestamps, and any other
pair makes them false; `lte` and `gte` are `eq` or the strict order. Swift (the
row store's predicate comparator): two values of the same type compare by
value, and a uuid against text as the uuid's uppercase text; any other pair of
different types, and two arrays whose first unequal element pair is itself
incomparable, make `eq`, `lt`, `lte`, `gt` and `gte` false. In both ports
`neq` is true exactly when `eq` is false. The numeric rule is gated by Swift
`InMemoryNumericComparisonTests` and Rust `inmemory_numeric_comparison_tests`,
which include the upsert and nested-array controls. Gate: the shared fixture
`Tests/Conformance/dataset_sort_order.tsv` (NaN with payloads and sign,
±inf, ±0.0, ints and floats around 2^53 and 2^63, text in byte order, and
NULL). Both ports read it: Swift `DatasetSortOrderTests`
(PersistenceKitTests), Rust `dataset_sort_order_tests` (in-crate). The
InMemory surfaces are gated by Swift `InMemoryDatasetSortOrderTests`
(PersistenceKitDatasetTests) and Rust
`inmemory_dataset_orders_by_the_dataset_sort_order`.

**I-27 (dataset f64-only float statistics):** `columnStats` returns
`TypedValue.float(Double)` / `TypedValue::Float(f64)` for the `min`
and `max` fields of REAL columns, never f32. This enforces the
cross-leg wire rule so Swift and Rust produce identical JSON text on the
MCP tool surface regardless of which leg handled the query.

**I-28 (a primary key is its exact stored value):** a row's identity is its
stored primary-key value, in every backend and both ports; a TEXT key is
compared by bytes. Ids are neither case-folded nor canonicalised on write.
SQLite declares a TEXT primary key with no COLLATE clause (BINARY collation);
in SQLite and in memory a `.uuid` / `TypedValue::Uuid` value is stored as its
uppercase hyphenated text (PostgreSQL stores it in its native uuid type, which
has no letter case). So two
ids that differ only in letter case (`2A69...` and `2a69...`) are two rows,
which is what populated estates hold: the Swift port writes UUID ids
uppercase and the Rust port lowercase. The in-memory backend keeps the same
rows for the same writes: it holds a row under its `RowKey` together with
that stored text, because the `RowKey` of a TEXT key (§ 10, D-2) parses a
UUID-shaped id without regard to case and is shared by such twins in every
backend. An insert under the other spelling is a new row; an insert under
the same text is `duplicateKey` / `DuplicateKey`; an upsert updates only the
row with the same text. SQLite stores a `.uuid` as its uppercase text, so
there a `.uuid` and that text are one stored value; the in-memory backend,
which holds values as written, compares them as one value in every predicate
(`eq`, `neq`, `in`, the orderings) and in the upsert conflict search. So a
`.uuid` operand finds a row written as the text and the reverse, and an upsert
of `.uuid(u)` over the row keyed by the text of `u` merges into that row
(columns it does not name keep their values) exactly as SQLite's
`ON CONFLICT ... DO UPDATE` does. The lowercase text is a different value. PostgreSQL compares a TEXT key by bytes too. Readers
that want both spellings ask for them (LocusKit's structured `idIn` tier);
storage never merges them. Gate: `PrimaryKeyLetterCaseParityTests.swift`
(PersistenceKitSQLiteTests) and `primary_key_letter_case_parity_tests.rs`, the
same writes against the in-memory and SQLite backends.

## § 5: Behavioral contracts

**B-1 (auto-commit outside a transaction):** the sub-stores reached
through `storage.rowStore` etc. auto-commit each single operation. For
multi-operation atomicity, use `transaction(_:)`, which exposes the same
sub-store protocols bound to one connection.

**B-2 (transaction atomicity):** if the `transaction` block throws, the
transaction rolls back and no write within it is visible. If it returns,
all writes commit together. The three sub-stores inside one transaction
(`rowStore`, `blobStore`, `auditLog`) share one connection (Q6).
`observer` and `datasetStore` are not part of `StorageTransaction`.

**B-2a (a foreign write never joins an open transaction):** while a
`transaction` block is open, a row, audit or blob write to the same storage
from anyone other than the transaction's owner waits until the transaction
commits or rolls back. It then runs on its own (auto-commit, B-1), in
arrival order with the other writes that waited, before any transaction that
arrived after them. It is never rolled back with the open transaction and
never committed early with it. On SQLite and InMemory the owner's writes,
through the transaction's sub-stores or any other handle on the same storage
(`storage.rowStore` included), run inside the transaction without waiting. On
PostgreSQL only writes through the transaction's own sub-stores are in the
transaction (see below), so every block writes through the handle it is given
(see "Block handles" below). Waiting lasts as long as the transaction; there
is no timeout that lets the write in.
- Block handles: every block in every kit writes
  through the block's own handles (`txn.rowStore` / `txn.row_store()`, and the
  blob and audit handles), never through `storage.rowStore` or a kit store
  that writes through it. A kit store a block calls takes the block's row
  store as a parameter (Swift `into rowStore:`, Rust `*_into(.., rows)`). The
  storage's decorators wrap the transaction's own handles, so a block gets the
  same behavior as the storage's handles, inside the transaction:
  - CachingRowStore: the block's row store is a view that shares the storage's
    cache (Swift `transactionView(of:)`). Its writes evict the shared entries
    they touch; its reads go to the transaction and never read or fill the
    cache. Every present entry is evicted when the block ends, on commit and
    on rollback, so no reader keeps a row a rolled-back block changed; a read
    in flight across that eviction does not admit its row afterwards (an
    eviction generation, both ports). Rust builds one `CachingRowStore` per
    caching-enabled storage when the storage is constructed (`new`), and
    `row_store()` returns that shared cache; there is no per-handle cache. A
    Rust block's row store is the transaction's own and is uncached on every
    backend, so uncommitted
    rows never enter the shared cache; every transaction end, commit or
    rollback (and unwind), evicts all present entries, the same rule as Swift.
    A non-caching storage hands the block its plain row store.
  - SensitivityFilteredStorage (LocusKit): the block's row store is the
    ceiling filter over the transaction's row store, so an inbound sync write
    inside a block passes the same gate.
  - DerivationSyncStorage (GLK) and the LocusKit source-mutation transaction
    already wrap the transaction's row store.
  - Test doubles that decorate `rowStore` decorate the block's row store too.
  A Rust block that fails with the caller's own error type runs through
  `with_transaction`, which returns the block's error after the rollback.
- Owner, Swift: the task running the block, its child tasks (`async let`,
  task groups), unstructured `Task {}` it creates, and every actor hop of
  those (a task-local carries the transaction's id). `Task.detached`, a
  DispatchQueue hop or a separately running consumer task is foreign: a block
  that waits on such a task while that task writes to the same storage waits
  forever. A `Task {}` created inside the block that opens its own
  `transaction` while the block is still open is treated as the owner nesting:
  on SQLite it fails at once with `transactionConflict` (B-3, B-23); on
  InMemory it runs alongside the block with its own snapshot, so either
  rollback can erase the other's writes. Do not open a transaction from such
  a task before the block returns.
- Writes to a second storage inside a block: see B-2b.
- Owner, Rust: the thread running the block. Every Rust transaction is a
  `transaction` block (there is no explicit begin/commit API), and a block
  releases its bracket on unwind, so a panic inside it never leaves the
  bracket owned.
- SQLite: one connection serves every handle, so the backend holds foreign
  writes at the write wrappers. A nested `transaction` from the owner keeps
  B-3 (Swift fails at once with `transactionConflict`; Rust nests as a
  SAVEPOINT). Neither port has an explicit transaction bracket: the block is
  the only way to open a transaction, so every transaction has an owner and
  follows this rule. Dataset `appendRows` / `append_rows`
  from another task (thread) waits for an open transaction and then commits
  on its own; from the owner inside its block it runs as a SAVEPOINT of the
  block's transaction (both ports), committing and rolling back with it.
- Schema and dataset DDL are writes under this rule on SQLite and InMemory:
  `open`, `migrate`, `renameSchemaKit` / `rename_schema_kit`, `createDataset` / `create_dataset` and
  `dropDataset` / `drop_dataset` (Swift both backends, Rust SQLite). From
  another task (thread) they wait for an open transaction; from the owner they
  run inside it (a migration hop or ladder replay nests as a SAVEPOINT on
  SQLite, both ports). `mergeShard` / `merge_shard` (the CorpusKit shard merge on
  SQLite) is a gated write too in both ports; from inside the owner's own
  transaction it is refused before the connection is touched, because it opens
  its own BEGIN IMMEDIATE and a shard attached inside the open transaction
  could not be detached until that transaction ends. Exception: the Rust InMemory dataset store keeps its tables
  in state of its own that no `transaction` snapshots or restores, so its
  DDL and batches are not gated. `openExisting(schema:)` / `open_existing`
  registers declarations and writes nothing, so it is not a gated write on any
  backend: on SQLite, in both ports, it does not wait for another task's or
  thread's open transaction and takes no write turn (B-27).
  On SQLite a rolled-back transaction also restores the table declarations and
  kit ownership that a `migrate`, ladder replay or schema open inside it
  replaced, created or pruned. Each such write records the declaration entries
  it touches in the same undo log the `renameSchemaKit` ownership move uses
  (I-7a), and rollback replays that log in reverse write order, so the disk
  layout and the in-memory declaration map return together. A rolled-back
  nested level (Rust savepoint level) restores only the entries it wrote; an
  outer COMMIT keeps them (S-50). A `migrate` that is refused, or whose first pending hop fails inside the transaction and is caught by the owner, which then commits, leaves the declarations it found (I-7a, S-59, S-88); where an earlier hop committed before a later hop failed, the declarations are those the last committed hop left (I-7a, S-89). An undo restores a `previous` declaration only while the registry still holds the registration this transaction wrote, in both ports (K-569). A registration made by `openExisting(schema:)` / `open_existing` after the transaction began therefore survives this transaction's rollback, whatever its layout, whether it is made by the owner inside the block or by another task or thread while the block is open; the call records no undo entry of its own. Both ports tell a registration from a later one by the registration itself, not by its layout, so a later `openExisting` of a layout identical to what the transaction wrote survives too. InMemory is covered by its whole-state
  snapshot above. PostgreSQL's `migrate` does not join the owner's transaction
  (the list above names SQLite and InMemory only), so each hop commits on its
  own and registers its resulting declarations when it commits (on a nil start,
  with the target schema's metadata, S-91). A later failed
  hop leaves those committed declarations in place (S-89); a refused or
  first-hop-failed PostgreSQL `migrate` leaves the declarations it found. The
  owner's rollback does not undo PostgreSQL's independently committed hops.
- InMemory: the block mutates live state and rollback restores a whole-state
  snapshot, so another task's (thread's) transaction also waits for the open
  one, FIFO with the waiting writes; a transaction opens only once no foreign
  plain write is in flight. A nested owner transaction runs with its own
  snapshot, as before; it keeps the outer transaction's buffered
  notifications (its commit leaves its events for the outer commit, its
  rollback drops only its own). Dataset `appendRows` is the same unit: one
  owned transaction, so a foreign write never lands inside a batch that a
  failing row then restores away.
- A panic in a Rust `transaction` block rolls the level back and releases the
  bracket on the way out (both backends), and a foreign writer then proceeds.
  A COMMIT that fails rolls the level back before the bracket is released, so
  a released bracket always means the connection is outside the transaction.
  Only the owning thread can release a bracket.
- InMemory nested levels nest strictly (Swift): a nested transaction must be
  opened from inside the innermost open level. Two sibling child tasks of the
  owner cannot hold nested levels at once; the second is refused with
  `transactionConflict`. A level (outermost included) cannot commit while a
  level opened inside it, e.g. by an unstructured `Task {}` that outlives
  its parent, is still open: the commit is refused, the level rolls back,
  and it throws `transactionConflict`. A level that rolls back with levels
  open above it orphans them: an orphaned level's end touches no state, its
  rollback rethrows and its commit fails with `transactionConflict`. (Rust
  ownership is per thread, so nesting there is always sequential.)
- InMemory limitation (not new): a write from the owner's own task family
  (the outer body, or a sibling child task) made while a nested level is
  open lands inside that level, and is erased if that level rolls back.
- A held write or transaction is never let in early. Every 30 s it is still
  held, the backend logs a stall report naming the open transaction (Swift:
  OSLog fault, category `PersistenceKit.TransactionGate`; Rust: stderr).
- PostgreSQL: every transaction runs on its own pooled connection and every
  plain write on another, so a foreign write is already its own server
  transaction and is isolated by the server. Every block writes through its
  own handles (above), so all of a block's writes are on its one connection
  and commit or roll back together; a block needs one pooled connection. A
  write through `storage.rowStore` from inside a block would run on another
  connection outside the transaction, which is why no block does that.
- Reads are not gated. On SQLite (one connection) and InMemory (live state) a
  read from any task while a transaction is open sees its uncommitted writes.
  PostgreSQL reads on other connections see committed data only.
- Change notifications at commit: on SQLite, InMemory and PostgreSQL, in both
  ports, every row and blob change written inside a transaction is buffered.
  After the outermost COMMIT succeeds the buffer is delivered once, in write
  order; a rollback (or a failed COMMIT) discards it. A nested level that rolls
  back discards only its own changes; one that commits leaves them for the
  enclosing level. An observer therefore never sees a change that is rolled
  back. Writes outside a transaction are delivered after their statement
  succeeds. Where the backends differ: Swift SQLite delivers row and blob
  changes inline on its backend actor, as one write-ordered sequence, whether
  or not a transaction wrote them; Swift InMemory delivers a transaction's row
  changes, then its blob changes; Rust SQLite delivers its blob changes on the
  same terms as Swift SQLite (B-11), so the two ports agree for SQLite blobs.
  PostgreSQL issues no SAVEPOINT in either port, so its buffer belongs to the
  outermost transaction and is discarded when that transaction rolls back.
  Dataset `appendRows` / `append_rows` on SQLite reports one insert per row
  through the same buffer, in both ports; the Rust InMemory dataset store keeps
  its tables in state of its own with no observer and reports nothing.
  A nested level whose `ROLLBACK TO SAVEPOINT` fails poisons the transaction:
  its outermost commit refuses and rolls back as a whole, so rows whose
  notifications were dropped never reach disk. The Rust fault-seam test of a
  full disk inside a nested block drives this rule (B-2c).
  Update and delete on SQLite and PostgreSQL emit one change per affected row
  that has a key, keyed as B-11 states: from the declared primary key, or from
  `row_id` for a table with no declared primary key. PostgreSQL reads the key
  from `RETURNING`. A table with no key column (B-11) emits none.
Gate: `ForeignWriteGateTests`, `CommitNotificationTests` and
`BlockHandleAtomicityTests` (PersistenceKitSQLiteTests, both backends),
`PostgreSQLBlockHandleTests` (gated on `POSTGRES_TEST_URL`),
`foreign_write_gate_tests.rs`, `commit_notification_tests.rs` and
`block_handle_atomicity_tests.rs` (its PostgreSQL case gated on
`PERSISTENCEKIT_PG_URL`). Kit gates: `BlockHandleOnlyStorage`
(PersistenceKitTestSupport, not PersistenceKitSQLiteTestSupport; Rust
`test_support`, feature `test-support`, debug assertions required per § 3)
refuses an outer-handle write while a block is open, and each kit's block
sites run under it.

**B-2c (a transaction that ends underneath its block):** after a full disk,
an I/O error or an out-of-memory error, SQLite can roll the whole open
transaction back by itself while the block is still running. On SQLite, in
both ports, the backend checks the connection's autocommit state after any
write that fails inside an open transaction, including a pre-read
that a write runs first (that of an upsert with conflict columns or of an
observed update), and before COMMIT (Rust also before the RELEASE of a nested
level; a failure there in Swift is caught by the write's own check). If the
transaction has ended, it is marked ended: the
failed write, every later write in the block and the COMMIT fail with
`StorageError.transactionEnded` / `TransactionEnded`, so nothing the block does
after the error is committed on its own, even when the block catches the
error. The block's transaction is closed as rolled back and the storage is
usable afterwards. A test-only seam fails a chosen write as a full disk does
(it rolls the transaction back and returns SQLITE_FULL): Swift
`SQLiteBackend.injectDiskFull(atWrite:)` and `injectDiskFullAtNextPreRead()`
(DEBUG builds only, reached through `@testable import`), Rust
`SqliteStorage::inject_disk_full` and `SqliteStorage::inject_disk_full_at_next_pre_read` (only under `cfg(test)` or the
`test-support` feature, which requires debug assertions; § 3). InMemory has no such state. Gate: `TransactionEndedTests`
(PersistenceKitSQLiteTests), `transaction_ended_tests.rs` (in-crate) and
`transaction_ended_pre_read_tests.rs` (Rust integration group).

On PostgreSQL, in both ports, the rule covers any failed statement. After a
statement error, the server aborts the whole transaction. Every later
statement in it fails, and a COMMIT of the aborted transaction rolls it back
while the client sees success. So the first statement of a block that fails
on the transaction's connection marks the transaction ended. That statement
fails with its mapped error, the same in both ports (§ error table): a unique
violation (SQLSTATE 23505) is `duplicateKey` / `DuplicateKey`, the append-only
trigger (SQLSTATE P0001, "table <name> is append-only") is
`appendOnlyViolation` / `AppendOnlyViolation`, and any other server error is
`backendError` / `BackendError`. A statement can also fail after it has
started, while its rows stream (a trigger or function raising on a later row,
a runtime error in a scan): that failure is the statement's own and maps the
same way, in the pooled store and in a block alike, for every PostgreSQL read
and write (`query`, the lenient scan, `count`, the audit `iterate` and
`count`, the blob reads, introspection and dataset reads, and the counted
`update` / `delete`). Swift maps it in the row sequence every statement
returns (`PostgreSQLRows`), and reads a statement whose rows it does not use
to the end (`executeSimple` for transaction control, DDL and custom migration
SQL; `executeDrained` for parameterized writes) so a late failure is raised,
not left unread.
Rust's driver reads every row before `query` returns (`query_raw` streams map
each row's error too), so the failure arrives through the same mapping.
Live gate: Swift `PostgreSQLStreamedErrorTests`, Rust
`live_scan_failing_mid_stream_pooled_raises_the_typed_error` and
`live_scan_failing_mid_stream_in_a_block_ends_the_block`. Every later
operation on the transaction's row store, blob store and audit log fails with
`transactionEnded` / `TransactionEnded` before it reaches the connection,
reads included, and so does the COMMIT. The backend then issues ROLLBACK.
A block that passes the statement's error up fails with that error. A block
that catches it and returns normally fails with `transactionEnded` at the
COMMIT. Either way nothing in the block is committed, and the storage is
usable afterwards. A connection whose ROLLBACK fails is discarded, not
returned to the pool, in both ports. Rust also discards the bracket
connection when the block panics, and issues ROLLBACK after a failed BEGIN
or COMMIT, so a connection never returns to the pool inside an open
transaction.

Only a failed statement marks the transaction. A failed identifier check,
encryption, decryption or row decode inside an operation leaves the server
transaction intact, so it does not mark. Swift marks in `executeSimple`,
`executeParameterized` and the row sequence it returns (`PostgreSQLRows`, for
a failure while rows stream), which see the running
transaction's `PostgreSQLTransactionState` through a task-local; only the
sequence's own errors mark, never an error the caller's loop body raises. A
cancellation while rows stream marks the transaction too, and is rethrown as
the `CancellationError` it is, not mapped.
Rust marks on the driver error of every `execute` / `query` / `query_one` in
the transaction's stores.

The kits issue no SAVEPOINT on PostgreSQL, so no statement error is scoped
below the transaction. A nested `transaction` call checks out its own
connection and opens its own transaction.

A block that tolerates a failed write is affected: the ConvergenceKit
federation and CloudKit tombstone arms tolerate a failed clear of the
column-HLC side table. On PostgreSQL such a block fails with
`transactionEnded` instead of committing nothing while it reports success. The
hard delete itself is not tolerated (CONVERGENCEKIT_SPEC 1.22.0, B-9): its
error leaves the block, so nothing in it commits on any backend.

Unit seams drive this without a server. Swift: the DEBUG-only
`PostgreSQLTransactionState.injectStatementFailure()` and
`PostgreSQLBackend.runBlockThenGate`. Rust: `TxState`'s
`inject_statement_failure` under `cfg(test)`, and `run_block_then_gate`.
Gate: `PostgreSQLTransactionEndedTests` (PersistenceKitPostgreSQLTests; its
live case is gated on `POSTGRES_TEST_URL`), and `transaction_ended_pg_tests`
(in-crate, `postgres.rs`). Rust's live case is
`postgres_caught_duplicate_key_rolls_the_block_back` in
`block_handle_atomicity_tests.rs`, gated on `PERSISTENCEKIT_PG_URL`.

**B-2b (cross-storage write order):** a "storage" here is one `Storage`
instance together with its decorators (CachingRowStore,
SensitivityFilteredStorage, DerivationSyncStorage, and the like). A
transaction block never writes to a second storage while it is open. Under
B-2a such a write waits whenever the second storage has a foreign transaction
open; if that transaction's owner is in turn waiting to write into the first
storage, neither can end, and nothing times out (B-2a lets no held write in
early). The default rule: write to the second storage after the block returns.
A fixed order (first storage, then second) is allowed only where the owning
kit's SPEC names that order. A block also never awaits a `Task.detached`,
DispatchQueue hop or separately running consumer that writes to its own
storage (B-2a, owner). A second `Storage` instance opened on the same SQLite
file is not gated at all: its write competes for the file lock and fails with
SQLITE_BUSY once SQLite's busy wait runs out, rather than waiting for the
block. Such a cycle is visible
only through the stall report: every 30 s a held write is still waiting, the
backend logs a report naming the transaction it waits on (Swift: the
transaction id in an OSLog fault, category `PersistenceKit.TransactionGate`;
Rust: the owner thread on stderr).

**B-3 (isolation levels):** `readCommitted` is the default. SQLite maps
all three levels (`readCommitted`, `repeatableRead`, `serializable`) to
`BEGIN IMMEDIATE` on writable storage and is effectively serializable under WAL.
Frozen-activated SQLite uses `BEGIN DEFERRED` for read-only transactions (B-35). PostgreSQL
maps to the standard levels; InMemory snapshots at transaction start and
behaves as serializable for all three. Nesting: an owner's nested
`transaction` fails at once with `transactionConflict` (Swift SQLite,
B-23), runs as a SAVEPOINT
(Rust SQLite, and owner `appendRows` in both ports), or opens a snapshot level
(InMemory); see B-2a.

**B-4 (query ordering and paging):** `query` returns rows matching the
predicate, ordered by the supplied `[OrderClause]` (ascending default),
with optional `limit` and `offset`. A nil predicate matches every row in
the table.
- **Ordering.** SQLite and PostgreSQL order in SQL. The InMemory backend
  orders by the dataset sort order (I-26) in both ports: Swift
  `datasetSortCompare`, Rust `dataset_sort_cmp`, shared with the dataset
  stores. Predicates keep SQL comparison semantics except for PostgreSQL
  RowStore text range predicates as specified below.
  - On PostgreSQL, in both ports, ORDER BY on a column typed as text in the
    table declaration (declared or generated) uses `COLLATE "C"`: the byte
    order of the stored value, independent of database collation. In a UTF8
    database, plaintext text order matches InMemory (I-26) and SQLite BINARY.
    A Mode 2 protected column stores ciphertext and orders by it, as on SQLite.
    On PostgreSQL that ciphertext is `\x` lowercase-hex text (B-12b), which
    orders in the envelope's byte order.
  - On SQLite and PostgreSQL, in both ports, ORDER BY on a column declared
    fingerprint sorts its stored 32 wire bytes (B-21: `block0` through
    `block3`, each 8 little-endian bytes) in byte order. InMemory orders it by
    the dataset sort order (I-26), so a fingerprint order can differ between
    InMemory and the SQL backends (ADR 0232; status: not built for Swift
    SQLite, which still stores each block big-endian, B-21).
  - A table without a declaration, or a column absent from its declaration,
    gets no COLLATE and orders by the database collation. Non-text columns are
    unchanged; PostgreSQL refuses COLLATE on non-collatable types.
  - A default-collation index does not serve this ORDER BY; no index changes
    are made, and the planner may sort instead.
  - On PostgreSQL, RowStore range predicates (`<`, `<=`, `>`, `>=`) on a
    column typed as text in the table declaration (declared or generated) use
    `COLLATE "C"` for stored UTF-8 byte order, independent of database
    collation. This matches ORDER BY for keyset paging (`WHERE col > last
    ORDER BY col`). It applies to query, including projected and skip-corrupt
    variants, count, update and delete, pooled and transaction-scoped, in both
    ports. Mode 2 protected columns compare stored ciphertext (the `\x`
    lowercase-hex text, B-12b). A table without
    a declaration or a column absent from it gets no COLLATE and uses database
    collation; non-text columns are unchanged. Equality, IN and LIKE are
    unchanged. StoragePredicate Literal rendering is unchanged so it matches a
    partial index's WHERE text; dataset predicates are unchanged because dataset
    TEXT columns already carry `COLLATE "C"` in their DDL. A default-collation
    btree index does not serve a `COLLATE "C"` range; no index changes are made.
  - The InMemory order is total: a column mixing types sorts by type rank.
  - Int and float values interleave by exact value, and -0.0 sorts before
    +0.0.
  - NaN sorts after +infinity.
  - Rust `sort_by` cannot panic.
  - Rows whose values compare equal keep an unspecified order, so cross-port
    tests use distinct values.
- **Paging.** A negative `limit` means no limit and a negative `offset` means
  no offset (Swift; Rust's are unsigned). SQLite reads them so natively,
  InMemory applies them, and PostgreSQL leaves them out of the SQL, since the
  server rejects them.

**B-4a (countGrouped / count_grouped):** `countGrouped(table:groupBy:where:)` /
`count_grouped(table, group_by, predicate)` returns one `RowGroupCount`
(`key: String?`, `count`) per distinct key among the rows the predicate matches,
without materializing full rows for the caller. `GroupKey.column(c)` keys on
the stored text of `c`; `.asciiLowercased(c)` maps only ASCII A–Z to a–z.
A NULL or absent value gives the nil key. No group has a zero count; no matches
return `[]`. The nil key comes first, then keys in ascending UTF-8 byte order
(PostgreSQL `COLLATE "C"`, SQLite `BINARY`).

Before reading any row, the backends check the table and column identifiers
(`invalidIdentifier`), then the table and column declarations (`undeclaredColumn`,
I-3b, S-190), then the column type (`typeMismatch`, expected text). A table with
no declaration is refused with `undeclaredColumn`. On a row-crypto estate,
SQLite and PostgreSQL then refuse a grouping column encrypted at rest
(`invalidQuery`). The Swift protocol default throws
`StorageError.featureGated(feature: "countGrouped")`; the Rust trait default
returns `StorageError::FeatureGated` with the same feature name.

**B-5 (upsert by conflict columns):** `upsert` inserts, or updates the
existing row when the named `conflictColumns` collide, returning the
`RowHandle` either way. `update` and `delete` return the affected-row
count, on every backend and in both ports, in the pooled store and inside a
transaction block alike. On PostgreSQL that is the server's count. A table
with a key column (B-11: its declared primary key, or `row_id` when it declares
none) runs `UPDATE` or `DELETE ... RETURNING <key column>`,
and both ports count the rows returned: Rust counts the `query` rows, Swift
counts the rows of `executeReturningRowKeys`. A table with no key column (B-11:
no declared primary key and no `row_id` column) runs the plain statement and
succeeds: Rust reads the server's affected-row count from `execute`; Swift
appends `RETURNING 1` and counts the rows with
`executeCountingReturnedRows`, because postgres-nio's row sequence exposes no
command tag. Only the keyed path ships key rows back, so a bulk keyed update
ships one row per row it changed. The server can fail such a statement while its rows stream (the append-only trigger raises on a row);
that error maps exactly as one at the statement's start
(`appendOnlyViolation`, `duplicateKey`, `backendError`) and marks the block's
transaction, as for every statement (B-2c). The callers that decide on
the count (the cache's eviction, the hashing dirty chain, QueueKit's claim and
`reply`, the grant revoke) therefore hold on PostgreSQL too. Live gate: Swift
`PostgreSQLAffectedRowCountTests`, Rust
`postgres_update_and_delete_return_the_affected_row_count`.

**B-6 (predicate short-circuiting):** `StoragePredicate.all([…])` and
`.any([…])` fold trivial `isTrue`/`isFalse` terms: an `all` containing
`isFalse` collapses to `isFalse`; an empty `all` is `isTrue`; dually for
`any`. The bitmap operators evaluate against `Int64` columns:
`bitmaskAll` is `(col & mask) == mask`, `bitmaskAny` is
`(col & mask) != 0`, `bitmaskNone` is `(col & mask) == 0`, `bitwiseEq`
is `(col & mask) == expected`; on a NULL or absent column each is UNKNOWN
and matches no row (I-5). A non-NULL value that is not an integer reads, on
every backend in both ports, as SQLite's `CAST(value AS INTEGER)` reads it: a
float truncates, and text or a blob reads its leading integer, else 0. The
read saturates at the Int64 bounds (1e20 and a longer digit run read as
Int64.max), reads leading spaces and a sign (`'  -12abc'` reads -12), and
reads no hex (`'0x1A'` reads 0). A value SQLite stores as text or a blob
(uuid, timestamp, json, fingerprint) reads through those bytes, a fingerprint
through its 32 wire bytes (B-21), a bool reads 0 or 1, and an
HLC reads as the signed packed integer SQLite stores. InMemory follows that
rule so it agrees with SQLite, and SQLite is the reference; PostgreSQL types the column, so no
such value reaches it (ADR 0231, ADR 0232; status: not built, InMemory still finds such a
bit test false and Swift SQLite still stores a fingerprint's blocks big-endian). `literal(p)` means exactly `p` on every
backend; the SQL backends write `p`'s values into the statement instead
of binding them (B-25).

**B-7 (generated columns, one meaning per backend):** a `GeneratedColumn`
carries a structured `GeneratedExpression` (bit-and/or/xor, fixed-count
shifts, equality), not a SQL string. SQLite and PostgreSQL render it to
identical `GENERATED ALWAYS AS (…) STORED` DDL; InMemory evaluates it
against the row at write time. All three realize the same integer
result. Generated columns are always STORED (PostgreSQL has no VIRTUAL
generated columns).

**B-8 (append-only tables):** a `TableDeclaration` with `appendOnly =
true` accepts INSERT and rejects UPDATE/DELETE. SQLite emits aborting
BEFORE-UPDATE/BEFORE-DELETE triggers; PostgreSQL attaches a raising
trigger; InMemory rejects in `RowStore.update`/`delete` with
`StorageError.appendOnlyViolation`.

**B-9 (vector-storage accommodation):** PersistenceKit exposes no `knn`
or any vector-search method, dense-embedding k-NN lives solely in
SynapseKit (the vector-ownership contract). Instead, every backend MUST accommodate a vector
workload's storage needs through the general `RowStore`/`BlobStore`
surfaces: (1) a vector-payload row (a 32-byte binary payload column and a
384-d float32 payload column, stored as `.blob`) round-trips
byte-for-byte through insert→query; (2) a bulk load of ≥1,000 vector
rows hydrates back fully via `query`; (3) `count` and `delete` operate
over those rows. The cross-backend conformance harness's vector fixtures
(§ 7) assert all three on InMemory, SQLite, and PostgreSQL. This is the
permanent, machine-enforced form of the original (misworded) vector
guarantee.

**B-10 (audit iteration order):** `iterate(after:rowID:limit:)` returns
events in HLC order, resumable via the `after` cursor and optionally
narrowed to one `rowID`. On SQLite and PostgreSQL a cursor read walks the
estate-wide chronological index `_storagekit_audit_chrono`
(`physical_time`, `logical_count`, `node_id`) from the cursor and stops at
the limit, so a page costs the page, not the log; both ports create it during
layout setup. `eventsForRow(_:)` returns one row's events in
HLC order for projection. The kit orders and persists; it does not fold
or project.

On PostgreSQL both ports use one `_storagekit_audit` layout (ruling R-35),
so a database either port made opens, reads and appends in the other:

| Column | Type | Null | Holds |
|---|---|---|---|
| `event_id` | TEXT | not null | event UUID, uppercase text |
| `hlc` | BIGINT | not null | `HLC.packed` (node << 56, logical << 40, low 40 bits of physical); primary-key dedup only, never an ordering key |
| `physical_time` | BIGINT | not null | HLC milliseconds, full precision |
| `logical_count` | BIGINT | not null | HLC logical counter |
| `node_id` | BIGINT | not null | HLC node id (signed) |
| `estate_uuid` | TEXT | not null | uppercase UUID text |
| `row_id` | TEXT | not null | uppercase UUID text |
| `verb` | TEXT | not null | |
| `before_adjective`, `before_operational`, `before_provenance` | BIGINT | null | before-state bitmaps; NULL is "no before-state" |
| `after_adjective`, `after_operational`, `after_provenance` | BIGINT | not null | after-state bitmaps |
| `before_lattice_anchor`, `before_lattice_qid` | BIGINT | null | before lattice anchor (UDC code, Q-ID pointer) |
| `after_lattice_anchor` | BIGINT | not null | after UDC code |
| `after_lattice_qid` | BIGINT | not null, default 0 | after Q-ID pointer |
| `actor` | TEXT | not null | |
| `reason` | TEXT | null | caller-supplied reason |

Primary key (`event_id`, `hlc`); indexes `_storagekit_audit_row_chrono`
(`row_id`, `physical_time`, `logical_count`, `node_id`) and
`_storagekit_audit_chrono`. Three changes bring an older PostgreSQL audit
table outside the packed layout to this one, in both ports: drop
`_storagekit_audit_row_hlc`, the index on (`row_id`, `hlc`) an older Rust
PostgreSQL layout created, so `hlc` stays indexed only as part of the primary
key; add `reason` when absent; add `before_lattice_qid` and `after_lattice_qid`
when absent (an older Rust PostgreSQL layout lacks them), with the types in the
table above. They are upgrade steps (ADR 0203): `mootx01 upgrade` runs them
through the storage layout upgrade, gated on the layout version, so a current
table runs none. An ordinary open runs none of them and refuses an audit table
that needs one, with the fix-it naming `mootx01 upgrade`, and leaves it
unchanged.
An audit table with the packed PostgreSQL layout
(`hlc_packed`, UUID-typed ids, `*_adj` / `*_udc` names) is refused at open in
both ports with a fix-it naming `mootx01 upgrade`, and left unchanged (in both
ports the check runs before any audit DDL). The I-7 layout check comes first;
a packed table behind a current layout stamp is refused with
`backendUnavailable` / `BackendUnavailable`. An audit-log call made on such a
database without a successful open fails with a backend error, not the
fix-it. The conversion is the audit-layout ladder, one declaration in each
port, internal to PersistenceKit (ADR 0210; the storage layout upgrade is its one
caller), in the schema-migrations target (Swift `PersistenceKitSchemaMigrations`, Rust
`persistence_kit_schema_migrations`), with kit ID `persistence-kit-audit`, version 1,
and one hop 0 -> 1 of PostgreSQL-only SQL. The hop's SQL is byte-identical in
both ports. Each port's test reads the shared fixture
`packages/kits/PersistenceKit/Tests/Conformance/postgres_audit_layout_conversion.sql`,
drops one trailing `\n` from it if present, and compares the hop's SQL to the
rest exactly. Only the `persistence-kit-audit` declaration passes the packed-table
check. The storage layout upgrade (`upgradeStorageLayout(of:admission:)` / `upgrade_storage_layout`) runs that ladder
without requiring a current storage layout stamp. The hop runs in one transaction and
derives the split columns from the packed value, renames, casts the ids to
uppercase text, swaps the primary key and indexes, and does nothing on a table
already in the layout, where it records version 1. `packed` keeps only 40
bits of physical time, so a converted row's `physical_time` is that
truncated value: converted rows sort before every row written since, and
their `physical_time` is not wall-clock milliseconds. The SQLite tables
keep their own column names (`*_adj`, `*_pv`, `*_udc`, `*_qid`).

The SQLite steps in the next two paragraphs are upgrade steps (ADR 0203). They
run only when `mootx01 upgrade` (or GeniusLocusKit's public upgrade routine)
calls the audit chronology repair and the storage layout upgrade, each gated on
the layout version, so a current table runs none and reads no audit row. An
ordinary open, `open(schema:)` and a plain `migrate` run none of them: an audit
table that needs one is refused with the layout refusal naming
`mootx01 upgrade`, and the file is left unchanged.

On SQLite, in both ports, an existing `_storagekit_audit` that lacks
`physical_time`, `logical_count` or `node_id` gains each missing column as
`INTEGER NOT NULL DEFAULT 0`, and the backfill sets it from the packed `hlc`
value. The fresh DDL declares the same `DEFAULT 0`. When any of the three is
added, the two chronological indices (`_storagekit_audit_row_chrono` and
`_storagekit_audit_chrono`) are dropped and rebuilt after the backfill: an index
created while those names resolved as DQS literals holds literal entries, not
the column values. Both packed-`hlc` indices (`_storagekit_audit_row_hlc` and
`_storagekit_audit_hlc`) are dropped, so a populated estate keeps `hlc` indexed
only as part of the primary key.

On SQLite, in both ports, the upgrade converts an existing
`_storagekit_audit` with the long column names an older Rust SQLite layout
wrote (`before_adjective`, `before_operational`, `before_provenance`,
`after_adjective`, `after_operational`, `after_provenance`,
`before_lattice_anchor`, `after_lattice_anchor` and, where present,
`before_lattice_qid` and `after_lattice_qid`). Each is renamed in place to
`before_adj`, `before_op`, `before_pv`, `after_adj`, `after_op`, `after_pv`,
`before_udc`, `after_udc`, `before_qid` and `after_qid`, so every row, the
primary key and the indices are kept. A missing `before_qid` is added as
`INTEGER` and a missing `after_qid` as `INTEGER NOT NULL DEFAULT 0`. The
conversion runs in one transaction before every other audit step; a failure
rolls it back, leaves the table unchanged and fails the upgrade. A table
without `before_adjective` is left as it is. On SQLite, in both ports, the
upgrade also adds `reason` when absent. `openExisting` (Rust `open_existing`)
writes nothing and does not convert, like every other open: a table with the
long names is read only after `mootx01 upgrade` has converted it. The install
reuse open (`adopt_reused_estate`) is an ordinary open and converts nothing.

**Audit chronology repair (B-10, explicit upgrade only):** an estate written
while the B-10 backfill ran with DQS on (the historical fixture shape: the
chronological indices built before the split columns existed, so their entries
are literal strings) holds audit rows whose split columns are wrong or NULL. An
estate written before the split columns, the `reason` column or the timestamp
normalization existed holds an older layout. `repairAuditChronology(of:admission:now:)`
in the schema-migrations target (Rust `repair_audit_chronology(storage, admission, now_ms)`;
I-7) brings either to the current state. It is an explicit upgrade call and,
like every entry of that target, refuses a missing admission first. Status: on
develop it is the `SQLiteStorage` method `repairAuditChronology(now:)` (Rust
`repair_audit_chronology(now_ms)`); PersistenceKit's firewall change moves it. `now` is a required argument, with no
default and no overload without it. The repair reads no wall clock; the only
new instant it writes is `now`, as the sentinel replacement stamp (CLAUDE.md
determinism rule; S-274). In both ports `mootx01 upgrade` calls it before the
estate's first schema open, on every SQLite file that holds a table; a file with
no tables skips it (Rust `repair_audit_chronology_before_schema_open` in
`apps/mootx01/rust/src/commands/upgrade.rs`, Swift
`repairAuditChronologyBeforeSchemaOpen` in
`apps/mootx01/Sources/mootx01/Commands/UpgradeCommand.swift`; the order is
tested by `apps/mootx01/rust/tests/integration/upgrade_schema_step_order.rs` and
`apps/mootx01/Tests/Integration/Mootx01CLIIntegrationTests/UpgradeSchemaStepOrderTests.swift`).
It returns `AuditChronologyRepairReport` with
`rowsRepaired` (`rows_repaired`, the exact number of rows restored) and
`rebuiltIndexes` (`rebuilt_indexes`, the names of the indices actually rebuilt,
lexically ordered as `_storagekit_audit_chrono` then
`_storagekit_audit_row_chrono`). The report counts only restored rows and rebuilt
chronological indices; the older-schema changes below are not in it. Ordinary
open does not run the repair and does not heal a stale index. The older-schema
steps live only here and in the storage layout upgrade: the ordinary open has no
copy of them (ADR 0203). The repair is gated: it first reads the layout version
and the table's columns and indices, and on a current table it returns an empty
report having read no audit row and written nothing. Status: on develop the
ordinary open still runs its own copy of the older-schema steps (the `reason`
column, the HLC columns and backfill, the timestamp normalization, the
packed-index drop and the long-name conversion); the ADR 0203 conversion removes
it.

Older-schema steps. The repair also brings an older audit table and migration
ledger to the current state. The steps below run in the repair's one transaction
(see Transactions), after the refusals. This list defines the changes, not their
execution order relative to the count or index inspection:

1. A `_storagekit_audit` lacking `reason` gains `reason TEXT`, nullable.
2. Each of `physical_time`, `logical_count` and `node_id` that is missing gains
   `INTEGER NOT NULL DEFAULT 0`. When at least one was missing, every row is
   eligible (see Eligibility), so the whole tuple of every row is restored from
   its packed value.
3. The timestamp rule below, applied to `_storagekit_migrations` when that table
   exists. An absent ledger stays absent: the repair creates no ledger table.
4. `_storagekit_audit_row_hlc` and `_storagekit_audit_hlc`, the packed-`hlc`
   indices, are dropped if present.

The repair writes no schema version stamp and emits no observer event for these
steps.

Timestamp rule. An `applied_at` in `_storagekit_migrations` that is
INTEGER 0, or the TEXT `1970-01-01T00:00:00.000Z`, is the unknown sentinel. The
repair's first transaction replaces each sentinel with one repair timestamp: the
caller's `now`, written as `YYYY-MM-DDTHH:MM:SS.fffZ` (UTC, three fraction
digits) by the canonical ISO 8601 formatter, whose rounding and year clamp apply,
so the stored text is that formatter's output for `now`. Every other INTEGER,
positive or negative epoch milliseconds, is converted to that same TEXT form by
the legacy timestamp normalization (Before the ladder), with floored division for
negative values, from its stored value and not from `now`. Non-sentinel TEXT
is not touched. A second call, with any valid `now`, finds no sentinel and no
INTEGER, so it performs no UPDATE and no file write, and the first stamp stays.

Refusals (below) precede every repair mutation. Eligibility uses the split-column
layout at entry, and the count reads `_storagekit_audit NOT INDEXED`, so it does
not depend on index state. Missing split columns are added before chronological
index inspection. Damaged chronological indices are rebuilt before the audit-row
UPDATE. The relative order of the remaining older-schema steps and the count is
not fixed across ports. A healthy or repeated call performs only read-only probes
within its transaction level, with no DML or DDL. Inspection judges each index by
its actual entries and not by metadata, a
stamp, or the index's `sqlite_master` text, because a definition can read
correctly while its entries are stale. The index's projection (`rowid` and the
split fields, plus `row_id` for `_storagekit_audit_row_chrono`) is read through
`INDEXED BY` and compared with the same projection read `NOT INDEXED`, in both
directions with `EXCEPT`, after a structural check that the index covers exactly
those columns. A missing index, a structurally wrong index, or an index whose
entries differ from the table in either direction marks that index for rebuild.
A damaged index is dropped and recreated before the row update. The row update
runs `NOT INDEXED` too, so its predicate reads the authoritative table even while
an index is stale. The audit-row UPDATE sets only the three split columns;
`event_id` and the packed `hlc` are the stable keys and are never rewritten.
The older-schema changes described above are separate from that UPDATE.

With all three split columns present at entry, a row is eligible when either
(a) any of `physical_time`, `logical_count` or
`node_id` is SQL NULL while `hlc` is non-NULL, or (b) all three split components
are zero while `hlc` is non-zero. An eligible row is restored as a whole tuple
with the same SET expressions the ordinary backfill uses, so a packed value
with an incomplete split is restored with all three components set from the
packed value, with zeros where the packed value has none. The recovery limit is
the shipped packed truncation: 40 bits of physical time, 16 bits of logical
count, and a signed 8-bit node id. A recovered `physical_time` is that
truncated value, not wall-clock milliseconds. The repair invents no clock and
adds no HLC decoder.

When step 2 added a split column in this call, every row with an integer packed
`hlc` is eligible, which is every row, because the type refusal below rejects
any other packed value. Packed-zero rows are counted and restore to zeros. A
surviving non-zero component of such a table is replaced by the packed value's
truncated component as well, so the restored tuple is one packed recovery and
never a mix of kept and recovered values.

Intact tuples are never rewritten, unless step 2 added a split column in this
call. A complete tuple with physical time zero and a non-zero logical count or
node is intact. So is a full-width modern tuple
and a packed-zero row whose split is complete. In a layout complete at entry,
intact rows are not counted.

Refusals come before any repair DML or DDL, as structured errors, and nothing is
written when one fires:

- A `now` whose canonical format is `1970-01-01T00:00:00.000Z` is refused as
  `invalidConfiguration(reason:)` (Rust `InvalidConfiguration { reason }`) with the
  reason `audit chronology repair now must not format to the epoch sentinel`. The
  check is a public input precondition of both entries, in both ports. It runs on
  every call, a healthy estate included, before any mutation. The format is compared,
  so every instant that formats to the epoch is refused, not only the zero instant.
  There is no clock fallback and no marker: the epoch text is the sentinel, and
  storing it would let a second repair with a different `now` write again.
- A table with any row whose `typeof(hlc)` is not `'integer'` (SQL NULL, TEXT,
  REAL or BLOB) is refused as
  `corruptStoredValue(table: "_storagekit_audit", column: "hlc", storedText: ...)`
  (Rust `CorruptStoredValue { table, column, stored_text }`). This holds even when
  that row's split tuple is complete, because a packed value of that type cannot
  yield a tuple. `storedText` is taken from the first offending row in rowid order:
  the literal word `NULL` for SQL NULL, otherwise SQLite's `quote(hlc)`, for example
  `'abc'`, `0.5` or `X'01'`. Invalid UTF-8 in that quoted text is decoded lossily with U+FFFD replacement characters in both ports. No new error case and no new decoder are involved.
- A `_storagekit_audit` that is not a real table (`sqlite_master` `type = 'table'`),
  including a view of that name, is `invalidQuery(detail:)` with the detail
  `missing audit table _storagekit_audit` (Rust `InvalidQuery { detail }`).
- A table missing `event_id`, `hlc` or `row_id` is `invalidQuery(detail:)` with
  the detail `_storagekit_audit missing required columns: <list>`, where `<list>`
  names each missing one of those three, comma-separated, in that order. The
  wording is the same in both ports. A missing `reason` or split column is not a
  refusal: step 1 or step 2 adds it.

An SQL engine failure, including an abort trigger fired during the repair, is
`backendError(underlying:)` (Rust `BackendError { underlying }`). Failures
propagate; a repair never returns a sentinel success.

Transactions. Every step of the repair, the older-schema steps included, runs in
one transaction level. Outside a caller transaction that level is the repair's
own `BEGIN IMMEDIATE` transaction under the connection's existing write
serialization. It commits that transaction on success and rolls it back on
failure. Inside a caller-owned transaction it runs as a savepoint that it
releases. It never commits the caller's transaction, and its row and index changes
stand or fall with the caller's eventual commit or rollback. When the enclosing
transaction remains open and `ROLLBACK TO SAVEPOINT` succeeds, a failure in the
repair's body rolls back only the repair's own level (its row changes and index
rebuilds together, so the original stale entries remain at that level) and leaves
earlier outer writes in place. The existing B-2c transaction-ended rules and
failed-savepoint-rollback poisoning rules still apply: SQLite may roll back the
whole transaction itself, and a failed `ROLLBACK TO SAVEPOINT` poisons the
transaction so its outermost commit refuses and rolls back as a whole. Earlier
outer writes do not survive a whole-transaction rollback. Low-level diagnostics
raised while rolling back a failed repair are not promised to be identical across
the two ports.

A healthy estate, or one already repaired, returns zero rows and an empty
`rebuiltIndexes` and performs no DML, no DDL and no file write. The repair
emits no observer event: this explicit maintenance path does not publish
`TableChange` notifications, even when it repairs rows.
Double-quoted strings stay off on the repair connection, as on every connection.

**B-11 (observer delivery):** `observe(table:events:)` returns an
`AsyncStream<TableChange>`. Every observer that delivers changes records
the subscription before `observe` (and `observeBlobs` / `observe_blobs`)
returns, in every backend and both ports: a change committed after the
call returns reaches that subscriber, and a change committed before the
call is not delivered to it. Delivery is at-least-once; ordering is
preserved within one observer but not across tables. Every observer
delivers every change, in every backend and both ports: row, blob and
dirty-chain streams alike. No change is dropped, and no drop signal is
sent. Writes do not block on subscribers; each subscriber's stream is
unbounded, so a slow subscriber's buffer grows until it reads.
`NoOpObserver` returns an immediately-finished stream and is the public type
for an observer that delivers nothing. No persisted backend uses it: SQLite,
InMemory and PostgreSQL, in both ports, deliver rows and blobs subscribe-first.
Update and delete emit one `TableChange` per affected row that has a key. The
key column comes from the table's declaration, in three cases.

1. **Declared non-empty primary key:** its first column, on every backend and
   in both ports. On PostgreSQL the key is read from `RETURNING`. On a
   single-column primary key a Uuid value is the key, and non-empty TEXT yields
   a deterministic row key (a UUID-text value comes back unchanged). SQLite's
   update keys each row by the delete rule, applied to the post-update key cell.
   The cell must have TEXT storage class. On a single-column primary key non-empty
   text yields the deterministic row key, with UUID text unchanged; otherwise only
   hyphenated UUID text yields a key. An update on a TEXT primary key therefore
   emits under the same key as that row's insert and delete.
   A primary key of exactly one column declared int is keyed on update and
   delete, on every backend, by the integer row key of the row's integer value
   (insert rule 3, below), the key that row's insert announced.
   Under a composite declared key whose first column holds a Uuid value or UUID
   text, the change key taken from that column does not identify a row, so a
   consumer must not apply such changes by key alone (PersistenceKit
   `rust/src/incremental_replication.rs:29-33`). When that first column is not a
   UUID, InMemory announces the composite row key of the row's primary-key values
   (insert rule 4, below) on update and delete, while SQLite and PostgreSQL emit
   no change. Known divergence (BUG K-639).
2. **No declared primary key** (the table is undeclared, or declared with
   `primaryKey: []`), on SQLite and PostgreSQL: the `row_id` column, when the
   physical table has a non-generated column of that name. A non-generated
   `row_id` column in the opened declaration names it with no probe. Otherwise
   the statement probes the physical table once, on its own connection (the
   transaction's connection inside a block), with no cache, so the next
   statement sees any DDL. PostgreSQL probes `pg_attribute` for the quoted table
   name, resolved through `to_regclass`, and excludes generated columns
   (`attgenerated = ''`); a missing relation reads as absent and does not abort
   the transaction. SQLite probes `pragma_table_info`, which omits generated
   columns.
3. **No key column** (case 2 finds no `row_id` column): the write runs as a
   plain statement and returns the engine's affected-row count. It records no
   change. PostgreSQL's count follows B-5: Rust reads it from `execute`, and
   Swift appends `RETURNING 1` and counts the returned rows, which carry no key.
   SQLite does not pre-read keys for such a write.

An insert or upsert keys its change, and the returned handle, from its written
values. On every backend, in both ports, the first rule that applies decides the key:
1. The first declared primary-key column, or `row_id` when the table declares no
   key, holds a Uuid value or text that is a hyphenated 36-byte UUID, in either
   letter case: that UUID is the key, whatever the key's length.
2. A single-column primary key holds other text: its deterministic row key.
3. A primary key of exactly one column declared int holds an integer value: the
   integer row key (§ 10, `integerRowKey` / `integer_row_key`) of that value
   (R-375).
4. A primary key of two or more columns: the composite row key (§ 10,
   `compositeRowKey` / `composite_row_key`) of all its primary-key values, in
   declared order.
5. Anything else mints a fresh key.

Scope of rule 3: the declared column type decides it. A single bool, bitmap,
float or timestamp key mints, even where storage keeps the value as an integer.
PersistenceKit stores no row key, so existing rows need no migration.

Scope of rule 4:
- Different composite values give different keys only when the first column
  holds no Uuid value or UUID text. A UUID-first composite keeps the first-column
  key, which does not identify a row, so a consumer must not apply its changes by
  key alone (PersistenceKit `rust/src/incremental_replication.rs:29-33`).
- An upsert derives from the written values. An absent primary-key column
  counts as Null, so writes that omit primary-key columns can share a key.
- InMemory announces the derived key on insert, update and delete. Its storage
  slots for composite-key rows stay distinct even when they share a key.
- SQLite and PostgreSQL update and delete of such rows emit no change (K-639,
  case 1 above).

An InMemory update that rewrites a single declared primary-key column announces
the post-update key, not the insert-time key.

A key from `row_id` (case 2) is decoded as follows. A Uuid value is the key, and
so is text that is a hyphenated 36-byte UUID, in either letter case. Any other
value (an integer, empty text, a blob, null) emits no change for that row, and
the row is still counted in the affected-row count. PostgreSQL decodes the cell
by its server type: a UUID column by value, and TEXT, VARCHAR, BPCHAR, NAME and
UNKNOWN columns as text. A cell of any other server type emits no change for
that row.

A declared table with `primaryKey: []` keys its changes as case 2 on every
backend. InMemory refuses update and delete on an undeclared table with an error,
so it records no change and counts no rows for them.

**S-55 (one key per row when the table declares no key).** A row in a table with
no declared key column (undeclared on SQLite and PostgreSQL, or declared with
`primaryKey: []` on all three backends) whose `row_id` decodes under the rule
above carries one change key, that `row_id`, on every write that changes it:
insert, upsert, update and delete, on SQLite, PostgreSQL and InMemory, in both
ports. The handle that insert returns (`RowHandle.key`) carries the same key.
An insert takes its key from the values it writes. When an upsert writes a
decodable `row_id`, that value keys its change whether it inserts or updates;
otherwise the stored-key fallback below applies. Two rows may share a `row_id`
in such a table, because no PRIMARY KEY is created for an empty key, and each
change is keyed by that shared value.

An upsert whose written values carry no decodable `row_id`, on a table with no
declared key column, keys a change that updates an existing row, and its returned
handle, from the matched row's decodable stored `row_id`, on every backend and in
both ports. **A2:** if the upsert writes an undecodable `row_id` over a decodable
stored one, it uses that stored value **before the write**. This fallback is for
upsert only: an UPDATE that writes an undecodable `row_id` records no change,
under the post-update and decode rules. In this fallback, "stored row" means the
row before the write. The handle never carries a key no stored row holds, with
one stated exception: **R1 (S-76)**, an upsert updating a stored row whose `row_id`
does not decode, with no decodable written `row_id`, records **no change** and
returns a **freshly minted handle key**. An upsert that inserts uses the insert
key rule above, subject to PostgreSQL's omitted-`row_id` rule below; its event
kind is `.update` / `Update` on SQLite and PostgreSQL and `.insert` / `Insert` on
InMemory. Known divergence (BUG K-640).

**A1:** an upsert that changes nothing because `ON CONFLICT DO NOTHING` hits an
existing row records no change on every backend. PostgreSQL returns no row from
`RETURNING` for that hit, and SQLite reports zero affected rows. A `DO UPDATE`
that writes identical values still records one update, subject to the key decode
rule above; an empty column diff is not a do-nothing result.

When the table has no `row_id` column, or the row's `row_id` does not decode, the
row carries no `row_id` key. An insert still needs a change key, so the backend
mints a fresh one for it. On every backend an update or delete of such a row
records no change and still counts the row, as S-45 states. This includes
InMemory's declared `primaryKey: []` rows.

A row key is never nil. An UPDATE carries the post-update key, including when it
rewrites the key column, on every backend and in both ports, subject to the
stated decode rule.

**Key pre-read failures (K-535, S-44).** On SQLite, in both ports, the key
pre-read that an update or delete runs (case 1 and case 2 above) is part of the
write. A failure to compile, prepare or step that pre-read, or the `row_id`
probe of case 2, fails the update or delete with `backendError` (Swift) or
`BackendError` (Rust). The write is not reported as a success with no change. A
key cell that is not TEXT is still skipped, and a table with no key column
(case 3) still writes plainly. The update pre-read also raises a value-decoding
failure, for example non-UUID text in a declared UUID column, as
`corruptStoredValue` / `CorruptStoredValue` before SQLite mutates anything, so the
row is left unchanged, in both ports. On SQLite, in both ports,
`transactionEnded` / `TransactionEnded` takes precedence when the failing pre-read has rolled back an open transaction.
An upsert's stored-key read is also part of the write: a read failure fails the
write and must never fall back to a minted key. On PostgreSQL in both ports,
when `row_id` is omitted from the written columns, the upsert takes a decodable
`row_id` from its `RETURNING` row as both the change key and handle key, including
on insert. Because `row_id` is absent from the SET list, this is the identity of
the row actually written, even when a conflicting row committed after the
statement snapshot or an omitted conflict column's default collides. This
choice does not depend on the pre-write CTE. If that returned value does not
decode, a CTE-visible hit follows R1 (no change, fresh handle mint); no CTE hit
follows the insert rule. A2, which writes an undecodable `row_id`, still uses the
CTE's decodable pre-write key. The materialized CTE captures and locks only
snapshot-visible matches, in the same statement on both connection paths.

**Known divergence (BUG K-638):** under READ COMMITTED, a conflict hit committed
after the statement snapshot whose post-write `row_id` does not decode (R1 or
A2) is still read as an insert, so the R1/A2 guarantee is not met for that
interleaving. An omitted conflict column whose default collides likewise
escapes the CTE; the undecodable returned-key fallback has the same limitation.
PostgreSQL 18 `RETURNING old.*` would close the pre-write capture gap; requiring
that version, or a retry design, is an open ruling.

**B-13 (cache read-through):** on a keyed row lookup, `CachingRowStore`
serves from its InMemory hot tier when the row is warm and admissible.
On a miss, it falls through to the backing `RowStore`, populates the
cache (subject to the sensitivity gate), and returns the result. Query
by predicate passes through to the backing store (no query-result
caching). `insert`, `upsert`, `update`, and `delete` pass through to
the backing store and synchronously invalidate the affected cache
entry. Storage-level schema evolution and shard merges evict every present
entry of the storage's own row-store cache instead (B-14). SQLite readers in
both ports take column metadata after the first step, so a read after a schema
change on the same connection returns the new shape, with or without the row
cache (K-427).

Only a predicate of the form `Eq(column, Uuid)` is a keyed lookup (`extractKey` / `extract_key` in both ports). A UUID-shaped TEXT value has two spellings, so a predicate on a TEXT key never reaches the hot tier. Rust drawer ids are TEXT, so Rust drawer lookups are not served from the cache, while Swift drawer lookups, which are typed UUID, are: a port asymmetry (K-435).

The cache's eviction generation counts invalidations only. Every eviction
that removes an entry because a row write, a transaction end, schema
evolution, the B-14 invalidator or a merge invalidated it advances the
generation; a capacity (LRU) eviction does not, because it removes no row
that a reader could hold stale. A read that began under one generation does not admit its row once
the generation has moved. Both ports follow this rule.

**B-14 (cache invalidation):** `CacheInvalidator` subscribes to
`StorageObserver` for insert/update/delete events on all tables. On a
`TableChange`, it invalidates the affected `RowHandle` in the
`CachingRowStore`. Whenever caching is enabled, each caching backend
(SQLite, InMemory, PostgreSQL) in both ports starts one invalidator over
its own observer registry's internal all-tables subscription. In Swift it
is an internal `CacheInvalidator`: SQLite and InMemory build it through the
package initializer `init(cache:changes:)`, PostgreSQL through the package
initializer `init(cache:changes:)` over its observer registry's all-tables
subscription (below). In Rust no backend
builds a `CacheInvalidator`; each starts the crate-private
`CacheInvalidatorRunner`, which calls the same `CachingRowStore::invalidate`
for each `TableChange`. The all-tables subscription covers every table,
including tables a later migrate creates, so the backend does not depend
on a table list fixed at construction. It is live
before the storage's initializer returns (B-11's subscribe-first rule), so
a change committed after the initializer returns reaches the invalidation.
The storage owns the invalidator for its lifetime: `close()` stops it, and
releasing the storage stops it too (Swift `deinit`, Rust `drop`). With
caching disabled, no invalidator runs.

The invalidator is a second line of defence. The synchronous write-path
invalidation in B-13 covers row writes, transaction ends, schema evolution and
SQLite shard merges: row writes invalidate affected entries; transaction ends,
schema evolution and SQLite shard merges evict every present entry of the
storage's own row-store cache. Schema evolution means `migrate` and the migration ladder run by
`open(schema:)` / `open` on all three caching backends (SQLite, InMemory,
PostgreSQL), in both ports.
Each schema-evolution entry point evicts on every path, success and failure,
including failure after an earlier ladder hop commits. A first open has an
empty cache, so its eviction is a no-op. A merge (`mergeShard` / `merge_shard`,
B-29) uses the same evict-all rule on success and failure, as a transaction
end does. Schema evolution and merges emit no TableChange, so other observers
are not notified. B-14 covers writes that bypass the decorator on SQLite and
InMemory. Dataset `appendRows` is covered by this asynchronous invalidation on
SQLite in both ports and on Swift InMemory; Rust InMemory keeps dataset state
separate from the row store, so no cached row is affected. On PostgreSQL, in
both ports, dataset `appendRows` emits one insert per row after its COMMIT, in
the SQLite dataset order, and evicts the row cache synchronously before it
returns (K-428). `dropDataset` (`drop_dataset`) emits no TableChange and evicts
nothing on any backend, SQLite included, so it is outside the write-coverage
statement above (K-428).

In Swift the proof is a foreign write
through the internal base store (the R-14 tests), because the public
surface has no bypass write path, so Swift B-14 is a second line of
defence rather than the only one. In Rust the backend's runner holds only
a `Weak` to the cache, exits when the storage closes or drops, and releases
the SQLite connection. The runner blocks on its change channel rather than
polling, so an idle runner makes no wake-ups; stop wakes it at once and it
exits. PostgreSQL runs its invalidator over its observer registry's
all-tables subscription in both ports, as SQLite and InMemory do. No
PostgreSQL server is provisioned for the default suite, so PostgreSQL
delivery is proved only where a server URL is supplied.

The public surface is unchanged. Swift `CacheInvalidator(cache:observer:tables:)`
calls `observe(table:events:)` for each listed table synchronously before
it returns, so a change committed after `init` returns reaches the
invalidation. Rust `CacheInvalidator::new` takes a `Receiver` that is
already subscribed, so the guarantee holds by construction. A caller that
attaches its own invalidator names its tables. The backend uses the
internal all-tables subscription instead. `cancel()` and `deinit` still
stop every observation.

**B-15 (LRU eviction):** the cache maintains an estimated byte size
for its entries and evicts least-recently-used entries when the total
exceeds `EstateCacheConfig.ceilingBytes`. Evicted rows remain
readable via the backing store on the next read.

**B-16 (temporal cache key isolation):** present and as-of reads are
keyed separately inside `CachingRowStore`. A `query` for the current
row (`nil` / `AsOfCoordinate.present`) and a `query` for a snapshot
timestamp (`AsOfCoordinate.asOf(hlc)`) produce distinct cache entries.
On a write (insert, upsert, update, delete), only the `present` cache
entry for the affected row is invalidated; historical snapshot entries
are immutable and are never invalidated (GC-pin guarantees snapshot
correctness). `TemporalCacheKey` is an internal implementation detail
and is not part of the public surface.

**B-17 (parent-chain invalidation):** `CachingRowStore` accepts an
optional `ParentChainProvider` callback at construction time. When
provided, any write or external `invalidate()` call also evicts every
cache entry for the Merkle-aggregate parent chain of the affected row,
as returned by the callback. When the callback is absent (the default),
no chain invalidation fires and behaviour is identical to prior versions
(backward-compatible). The callback is invoked with the table name and
`RowKey`; it must return synchronously and must not call back into the
same `CachingRowStore` (to prevent lock re-entry).

**B-12 (encryption is transparent to consumers):** an estate's
`EstateEncryptionConfig` selects mode 1 (plaintext), 2 (per-row content
ciphertext), or 3 (full-database, whole-file encryption). Consumers issue
the same reads and writes regardless of mode.

Mode 2 (RowEncryption) encrypts the `content` column value under an
AES-GCM-256 key and is the federation grant-granularity mechanism
(per-row keys). Mode 3 (FullDatabase) encrypts the ENTIRE database file
(schema included) at the storage layer, using each platform's native
whole-file mechanism: **SQLCipher on every platform** (`PRAGMA key` with the
raw 256-bit cipher key): the OpenSSL FIPS provider on the Rust port
(Windows/Linux), and the **CommonCrypto backend** (Apple CoreCrypto) on the
Apple port (iOS + macOS). Because the whole file is ciphertext, Mode 3 does NOT
also apply the per-row content seam (the seam is a no-op for FullDatabase). An
external process opening a Mode 3 file with a plain SQLite library cannot read
or alter the schema.

> **Implemented (the whole-file encryption contract).** Apple uses SQLCipher on CommonCrypto (Apple
> CoreCrypto, FIPS-validated), vendored from the Community Edition source, with
> the key from `KeychainKeyStore` (Secure-Enclave-wrapped). One whole-file
> mechanism across all platforms. Apple Data Protection (iOS), the macOS
> app-group container, and FileVault are additive defense-in-depth layers.

Activation: the whole-file key is **per-estate on both ports**, distinct estates
get distinct keys, so a key compromise is scoped to one estate. On the **Rust**
port a resident service makes the `db.key` file inside the estate's own directory
at startup with `ensure_install_key(estates_dir, backup)`, which keeps no key
code of its own (EstateEncryption Caller duty 1, ADR 0046). It takes the backup
location (`&InstallKeyBackup`) as a parameter and passes it to both custody
calls. It calls EstateEncryption's `load_install_key`; when that fails with
nothing at the key path, it calls `create_install_key`, which runs the R-78 scan, writes the key file owner-only
and never short (ESTATEENCRYPTION_SPEC § 8.2: mode `0600` on Unix, on Windows an
access list naming only the user the process runs as, with no fallback; S-559,
S-564) and writes its backup record (§ 8.6). When that create returns
`InstallKeyExists`, another starter won the race: `ensure_install_key` calls
`load_install_key` once more and returns its result, the key or its error, with
no further retry. Every error keeps EstateEncryption's text unchanged. A failed
SQLite initialisation in this process is `StorageError::SqliteInitializeFailed { rc }`
(R-272); every other failure, of either load or of the create, is
`StorageError::BackendUnavailable { reason }` with that text as the reason.
`SqliteStorage::new` loads that key through
EstateEncryption's `load_install_key` and opens the estate as FullDatabase when
the file calls for a key (below). On the **Apple** port the key is a per-estate
Keychain item keyed by the estate file path (`KeychainKeyStore(service:estateURL:)`);
the app and the managed server point at the same file, derive the same account,
and load the same key, then construct the estate with
`EstateEncryptionConfig.fullDatabase(key:)`. Both ports **dispose the key when the
estate is removed** (Rust: the caller removes the estate's files, then calls
`remove_install_key`, re-exported by this kit, which removes the key file and its
backup record and refuses while the directory holds anything else, rulings R-33
and R-45; the Apple side calls `KeychainKeyStore.deleteKey()`), so a key never
outlives the data it protected. Because the Apple account is a hash of the file's path, **a key follows
a moved estate file**: the layout capsules that move an estate store the existing
key under the new path's account (`KeychainKeyStore.storeKey`, which refuses to
overwrite an item) before the file moves, then remove the old item; the Rust
`db.key` moves with the directory and needs nothing. Estates with no key (tests,
pre-lockdown installs) remain plaintext, so existing call sites are unchanged.

`KeychainKeyStore` routes Keychain item calls through an item backend for tests, which run its logic over the in-memory backend through `InMemoryDatabaseKeyStore` so no test reads or writes the Keychain (R-326).

Rust also re-exports EstateEncryption's `repair_install_key(directory, &backup, key)`,
unmapped, and its result `InstallKeyRepair` (`Replaced`, `Recreated`, `Unchanged`)
(rulings R-79, R-200, R-237). The call restores this directory's backup key. A
`db.key` of the wrong length is replaced at `0600` with that key, atomically; a
regular one that cannot be read is refused with `InstallKeyUnavailable` at the key
path (`the key file cannot be read: <os>`) and left untouched, because its content
is unknown and it may hold a valid differing key (R-79, R-237); an absent one is recreated; an equal one is left as it is; a valid
differing key is refused with `InstallKeyBackupMismatch`, as is a supplied key that
differs from the backup. Swift re-exports none of the install key custody calls.
The Swift repair call is fenced: EstateEncryption compiles the Swift install key
file custody, `repairInstallKey` and `InstallKeyRepair` included, only under the
compilation condition `MOOTX01_HARNESS_KEYFILE`, which no shipping target defines,
and the Swift product key is the Keychain's (`KeychainKeyStore`). Ruling R-211, the
Swift harness fence, records this divergence on ESTATEENCRYPTION_SPEC K-8, H-1 and
H-2. Rust repair is unfenced (H-2), so the repair re-export is Rust-only.

Rust exposes the open's own install key path test as
`install_key_path_occupied(directory: &Path) -> bool`, a PersistenceKit function
in `encryption` and at the crate root (ruling R-32), so a caller that asks before
opening gets the answer the open acts on in the table below. `directory` is the
estate's directory, the parent of the estate file. The test lstats
`<directory>/db.key` (`install_key_path`) and does not follow a link at that
path. Anything there (a regular file, a symbolic link, dangling or not, a
directory, any other entry) is occupied: `true`. Not found is `false`. Any other
inspection error (permission denied on the directory, a path component that is
not a directory) is `true`, so the open goes on to `load_install_key`, which
reports the real state, rather than creating a plaintext estate beside a key it
could not see. `directory` is not normalised: a relative path resolves against
the process's current directory, and an empty path behaves as `.`, as the open
maps an empty parent to `.`. The answer is a snapshot of the directory when
called. It is not EstateEncryption's `InstallKeyPathOccupied` error, which the
custody calls return for a non-regular entry at the key path
(ESTATEENCRYPTION_SPEC K-3): a regular `db.key` is occupied here and is not that
error. Swift has no twin: Swift PersistenceKit reads no key file, its open takes
the whole-file key from the configuration, and the Swift key custody is the
Keychain's (`KeychainKeyStore`).

**The file decides (rulings R-32, R-38, R-55).** A SQLite open decides whether
the file is keyed from the file itself, in the classes of EstateEncryption's
`detect_estate_file_state` / `detectEstateFileState` (both ports, ruling R-43),
read through a SQLite connection's own file (B-35, "The other open paths and
the lock rule"), never from whether a key exists:

| File state | Key configured (Mode 3) | No key configured (Rust: left to the file) | Encryption off (`EncryptionMode` Off, ADR 0267) |
|---|---|---|---|
| `Plaintext` (the 16-byte plaintext header) | opens plaintext, `encryption_pending` true; the storage reports the plaintext configuration | opens plaintext; `encryption_pending` true when anything is at the install key path (Rust: `install_key_path_occupied`) | opens plaintext; `encryption_pending` false; nothing at the install key path is looked at |
| `Absent` / `Empty` (no file, or a zero-length regular file with one link) | refused beside a `<estate>.pre-encryption` aside (R-93, R-123); otherwise created keyed and cipher-checked (B-12, "The cipher check") | refused beside an aside (R-93, R-123); otherwise Rust: keyed with `load_install_key` and cipher-checked when anything is at the install key path (`install_key_path_occupied`), else plaintext; Swift: plaintext | refused beside an aside (R-93, R-123); otherwise created plaintext, never keyed, whatever is at the install key path |
| `Ciphertext` (anything else) | opens keyed and cipher-checked; a zero-length file that classifies here is refused instead beside an aside (R-123), with the guard's text | Both ports: a zero-length file that classifies here is refused beside an aside with the guard's text (`backendError` in Swift, `BackendError` in Rust; R-123), after the R-55 check. Otherwise Rust keys it with `load_install_key` and cipher-checks it; Swift refuses at construction (`backendUnavailable`, naming the path), since the Swift key comes only from the configuration | a zero-length file that classifies here is refused beside an aside with the guard's text (R-123); otherwise refused `backendUnavailable` / `BackendUnavailable`, naming the path, in both ports; no key is loaded |
| Any state, opened by the admission open (`admit`, B-35), in the classes the admission reads (B-35 step 5): a zero-length file with one link and an absent or empty `-wal` is `Empty` whatever `-journal` lies beside it, where EstateEncryption's `Empty` identity also requires the `-journal` to be absent or empty and its classifier reads such a file otherwise as `Ciphertext`; a zero-length main file beside a `-wal` that is not empty (anything but absent or a zero-length regular file with one link) never reaches this decision, as the admission refuses it by `lstat` first (`backendUnavailable` / `BackendUnavailable`, B-35 step 3) | the rows above decide whether the file is keyed; the key is the configured key only, and nothing is written beside the file | Swift: as the rows above, with no key (an existing ciphertext file is refused `backendUnavailable`). Rust: where a row above would load the install key, admission reads it with EstateEncryption's load-only `read_install_key(directory)` and never calls `load_install_key`, `new_database_key` or `ensure_install_key`: it never mints, restores or writes a key or a backup record. An install key it cannot read is refused with `BackendUnavailable { reason }` naming `<dir>/db.key` and stating that admission never restores or mints a key (the ordinary open, `restore_estate_install_key` or `mootx01 upgrade` restores it) | as the rows to the left; the admission reads no key and nothing at the install key path |

Encryption off is an explicit `EncryptionMode` case in both ports, never a flag: a caller that must not get a keyed
estate passes it, and the open then never looks at the install key path, so a key that appears there after the
caller's own check is never loaded (ADR 0267). An estate opened Off is a plaintext estate the caller chose, and
every reader outside PersistenceKit treats it so (ADR 0279):
- A reader of the estate's at-rest posture reads Off as plaintext. That covers GeniusLocusKit's preference table
  (`storesInClear`, both ports), its manifest posture, and `mootx01`'s open posture and its `UNENCRYPTED` notice.
- GeniusLocusKit's encryption pending is false under Off. It looks at no catalog key, `db.key` or install key path
  to work it out.
- Every shard the estate opens is opened Off too: it takes no key and stays plaintext.

Status: those readers still compare the mode with plaintext until GeniusLocusKit's and `mootx01`'s changes are on
develop. Off itself is not built in either port; Rust has no Off case, and its
"no key configured" column still lets the file and the key path decide.

- **Encryption pending.** `Storage.encryptionPending` / `Storage::encryption_pending()`
  is true when the estate is meant to be whole-file encrypted but its file is
  still plaintext, so it was opened plaintext: "encryption pending: run
  `mootx01 upgrade`", which encrypts it with the same key. It is decided once, at
  construction. It defaults to false for every backend that reads no file
  (InMemory, PostgreSQL); a `Storage` that wraps another forwards it (ruling R-40).
- **The key load is final.** Rust loads the install key with `load_install_key`,
  which recreates a missing key file from its backup record, serves the backup
  key for a key file it cannot read and leaves that file exactly as found
  (ESTATEENCRYPTION_SPEC K-6), and never creates a key. A failed load fails `SqliteStorage::new` with the
  library's fix-it text, unchanged (EstateEncryption Caller duty 2), as
  `BackendError { underlying }`; a failed SQLite initialisation stays
  `SqliteInitializeFailed { rc }` (R-272). `ensure_install_key`'s own load is the
  mint path and answers with `BackendUnavailable` instead (Activation, above). A plaintext
  file's key is never loaded. The admission open (B-35) is the one exception: it
  reads the install key with the load-only `read_install_key`, restores nothing,
  and refuses with `BackendUnavailable` when the key cannot be read (the
  admission row of the table above).
- **Restoring the install key without an open (Rust only, ADR 0299).**
  `restore_estate_install_key(db_path, backup)` restores an estate's install key
  and opens no database handle, so a caller that must not write the estate (a
  maintenance open that identifies the estate read-only) can restore the key
  first. It takes no `EncryptionMode`: under Off nothing at the install key path
  is read, made or restored, so a caller opening Off never calls it. It runs in
  this order, and each step refuses before the next one starts:
  1. It refuses a symbolic link at `db_path` with the ordinary constructors' I-29
     text.
  2. It classifies the file by path (`detect_estate_file_state`, one read-only
     open of the file, no database handle).
  3. It applies R-55.
  4. It applies the R-93 / R-123 orphan guard, a zero-length file included.
  5. Only then does it read a key.

  A `Plaintext` file, or an `Absent` / `Empty` file with no aside, answers
  `NotNeeded`, and nothing is read or written. A `Ciphertext` file loads the key
  with `load_install_key`, with `backup` `None` resolved to the platform default
  as the ordinary open resolves it. A readable `db.key` answers `AlreadyPresent`;
  the load may write a missing backup record. An absent `db.key` with a backup
  record is recreated and answers `Restored`. A `db.key` it cannot read, with a
  backup record, answers `Restored`: the key is served from the record and the
  damaged file is left exactly as found (K-6). It writes only key custody
  (`db.key` and its backup record), never the estate file, `-wal` or `-shm`. A
  guard refusal is `BackendError` carrying the guard's text verbatim. A failed
  load is `BackendError { underlying }` with the library's fix-it text unchanged,
  as in "The key load is final"; a failed SQLite initialisation stays
  `SqliteInitializeFailed { rc }`. It adds no `StorageError` case and no
  `StorageErrorClass`. Swift has no twin: Swift key custody is the Keychain's,
  and Swift re-exports no install-key custody call (R-211, ESTATEENCRYPTION H-2).
- **The mint refuses an encrypted estate (R-78, both ports).** A first key is
  minted only when no encrypted estate sits in the estate's own directory, the
  one holding the estate file. Rust `ensure_install_key(estates_dir, backup)` reaches the
  scan through EstateEncryption's `create_install_key`, only when `db.key` cannot
  be read; a readable key is returned without a scan. Its refusal is
  EstateEncryption's `installKeyMissingForEncryptedEstate` text, which has the
  shape below. Swift `createFirstKey(inDirectory:)` and `loadOrCreateKey(inDirectory:)`
  run it only when the Keychain has no item for the account; an existing item is
  returned (`loadOrCreateKey`) or throws `duplicateKey` (`createFirstKey`) without
  a scan. The scan is EstateEncryption's published encrypted-estate scan (the R-78
  scan in its SPEC). When it names an encrypted estate, the mint refuses with
  `backendUnavailable` (Rust `BackendUnavailable`) naming the key's location and
  that estate, and writes nothing. When the scan itself fails because SQLite
  initialisation failed in this process, Swift `KeychainKeyStore.refuseEncryptedEstate`
  and Rust `ensure_install_key` surface
  `StorageError.sqliteInitializeFailed(rc: Int32)` and
  `StorageError::SqliteInitializeFailed { rc: i32 }`, respectively (R-272).
  Every other scan error remains `backendUnavailable` (Swift) or
  `BackendUnavailable` (Rust), carrying the scan's text; in Rust that holds for
  every `ensure_install_key` failure, as Activation above says. Swift's two mint
  families keep their own Keychain errors: a Keychain read, random draw or add
  that fails is `backendError` from `loadOrCreateKey` and `backendUnavailable`
  from `createFirstKey`. No failure here makes a
  key. The encrypted-estate refusal has one shape in both ports: it names the key location and the estate,
  says MOOTx01 will not make a new key because a new key cannot open estates
  encrypted with the old one, says nothing was written, and tells the operator to
  restore the key from their own copy and start again. A directory shared with
  other estates means one encrypted sibling refuses the first key of a new
  estate. Swift keeps `createFirstKey()` and `loadOrCreateKey()`, which take no
  directory and do not scan, under R-81, so the callers in other kits that hold no
  directory keep building. Those two forms are removed in the install-key-custody
  removal step, a change for a later MAJOR release, once those callers move to the directory
  forms.
- **The pre-encryption orphan refusal (R-93, R-123, both ports).** An estate
  whose canonical file is missing, or is a zero-length regular file, while
  `<estate>.pre-encryption` exists is the recovery file of a swap that did not
  finish (ESTATEENCRYPTION_SPEC § 4.1). Every SQLite entry point that would open,
  create or attach an estate or shard file calls EstateEncryption's published
  guard (`checkPreEncryptionOrphan(at:)` / `check_pre_encryption_orphan`) on that
  path before it touches the path. The guard refuses when the canonical path is
  absent or a zero-length regular file and the aside exists; any other canonical
  entry passes the guard and opens normally. A refusal throws `backendError`
  (Swift) or `BackendError` (Rust) carrying the guard's message verbatim, names
  the aside, and writes nothing. The entry points are: Swift
  `SQLiteStorage(configuration:)` for every encryption configuration (its
  ciphertext arm runs the guard after the R-55 check, as the Rust `Ciphertext` arm
  does), the internal reopen after close, and the reopen after a geometry swap (used by
  `normalizeGeometry`); Swift `SQLiteShard(url:configuration:)` and `mergeShard`;
  the admission open of B-35 in both ports
  (`SQLiteStorage.admit`, Rust `SqliteStorage::admit`), which runs the guard on
  the estate path before anything is opened;
  Rust `SqliteStorage::new` (the `Absent` and `Empty` arms of the key decision,
  the `Ciphertext` arm after the R-55 check, and the row-encryption branch, which
  calls the guard directly), `SqliteShard::create`, `merge_shard`, and the
  raw-connection helpers `attach_with_install_key` and
  `apply_install_encryption_to_conn_with_backup`, which return the refusal as
  their `SQLITE_CANTOPEN` text. Rust has no reopen and no geometry swap.
  `apply_install_encryption_to_conn_with_backup` keys a connection its caller
  opened first. If the path was absent, that open has created a zero-byte file,
  so the helper sees an `Empty` file, and the refusal leaves that file on disk. A
  caller that opens a raw connection through `sqlite_open_v2` calls `check_pre_encryption_orphan` on the
  path before it opens, so a refused call creates nothing. The cipher check of B-12 ("The cipher check") runs after the key on each keyed branch of these paths, never before the guard. Swift vectors
  V1 to V19 are pinned by `PreEncryptionOrphanGuardTests.swift`; Rust vectors V1
  to V8 and V11 to V18 by `preencryption_orphan_guard_tests/`. The numbers are
  not shared across the ports: V9, V10, V14 and V15 are Swift reopen cases, and
  V11 is the Rust raw-connection ATTACH case. This is the PersistenceKit side of
  ESTATEENCRYPTION_INTERFACE caller duty 12. MINOR: additive in the API, with the
  behaviour change described in the 8.1.0 changelog entry.
- **Backup location.** The Rust load writes the backup record when it is
  absent (K-5). `EstateConfiguration::install_key_backup` names its location,
  `None` meaning `InstallKeyBackup::platform_default()`, resolved only when a key
  is loaded. A test or harness sets a folder in its scratch directory with
  `with_install_key_backup`, so it writes nothing into the user's home. The raw
  connection helpers `apply_install_encryption_to_conn_with_backup` and
  `attach_with_install_key` take the location as a parameter and decide by the
  same table (ruling R-40). `ensure_install_key` takes it as a parameter too, with
  no default and no second form: a resident service passes
  `InstallKeyBackup::platform_default()`, and a test passes a folder in its
  scratch directory. Swift keys from the Keychain and has no backup.
- **No estate through another name.** A zero-length regular file with more than
  one hard link classifies as `Ciphertext` (R-55); the open refuses it before any
  key is applied, naming the path and saying it has other links (EstateEncryption
  Caller duty 9), so no key is written into an inode another path reaches. A
  symbolic link at the estate path is refused by both ports' existing CAND-052
  check (R-46). Rust checks the link count on unix only (R-55).
- **RowEncryption (Mode 2)** keeps its configuration: its file is a plaintext
  SQLite file with encrypted content cells.

**The key form.** The whole-file key reaches SQL only as the raw-key literal
`"x'<hex>'"`, in `PRAGMA key` and in `ATTACH ... KEY`. SQLCipher reads it as a
raw key only when the hex is exactly 64 characters; any other text in the
quotes is a passphrase it runs through its KDF, and a bound key parameter takes
the same path, so a malformed key would key the file with a different, derived
key instead of failing. Both ports therefore check the key before every such
statement, with one check per port (Swift `SQLCipherRawKey.literal(forKeyHex:)`,
Rust `raw_key_hex_literal`): exactly 64 ASCII hex bytes, either case, counted
and tested as bytes (a Unicode digit class such as `Character.isHexDigit`
accepts fullwidth digits).

- A FullDatabase configuration whose key is not 32 bytes, including a zero-byte
  key, is refused when the estate is constructed (`SQLiteStorage(configuration:)` /
  `SqliteStorage::new`, whatever the file holds) and when a shard is created
  (`SQLiteShard(url:configuration:)` / `SqliteShard::create`), before any file is
  created or claimed, and by the admission open of B-35
  before it opens anything. Neither the public constructors
  (`EstateEncryptionConfig.fullDatabase(key:)` /
  `EstateEncryptionConfig::full_database_with_key`) nor the key itself change.
- A key in any other form at a SQL site (the shard ATTACH, a connection's
  `PRAGMA key`, the raw-connection helpers `apply_install_encryption_to_conn_with_backup`
  and `attach_with_install_key`) is refused before the statement runs, never
  attached or opened plaintext in its place. No key (none, or an empty hex) still
  means plaintext: no `PRAGMA key`, and `KEY ''` on an attach.
- The refusal is `StorageError.invalidConfiguration` / `InvalidConfiguration`
  with the fixed reason `the whole-file key is not a 32-byte raw key (64 ASCII hex
  characters)`, identical in both ports; it never contains the key. The Rust
  raw-connection helpers return it as their `SQLITE_CANTOPEN` refusal text.
- **The cipher check (K-333, both ports).** A key that was accepted does not prove
  that the file is encrypted: SQLCipher can accept `PRAGMA key` with no codec
  behind it, and the writes after it would then land in plaintext. So each keyed
  site runs EstateEncryption's cipher check (`requireCipherActive(_:schema:)` in
  Swift, `require_cipher_active` in Rust) right after its key statement succeeds
  and before any other statement. The check reads `PRAGMA <schema>.cipher_status`
  and passes only when the result is exactly `1`; any other result, or a failed
  status query, refuses the operation before any write. The keyed sites are Swift
  `SQLiteStorage(configuration:)` and `SQLiteShard(url:configuration:)`, on `main`;
  the reopen that `performMaintenance` drives, on `main`, which closes the
  connection before it throws; and `mergeShard`, on `shard`, which detaches the
  shard before it throws. The admission open of B-35, in
  both ports, on `main`. Rust `SqliteStorage::new` and `SqliteShard::create`, on
  `main`; `merge_shard`, on `shard`, which detaches before it returns the error;
  `apply_install_encryption_to_conn_with_backup`, on `main`; and
  `attach_with_install_key`, on its alias, which detaches the alias before it
  returns the error. A refusal is `backendError` (Swift) or `BackendError` (Rust)
  carrying EstateEncryption's message: it names the schema when the cipher is
  inactive, and names the cipher-status step when the status query itself fails.
  The Rust raw-connection helpers `apply_install_encryption_to_conn_with_backup`
  and `attach_with_install_key` return that same text as `SQLITE_CANTOPEN`. The
  refusal carries no key material. Unkeyed, plaintext, row-encryption and encryption-pending
  opens, and the plaintext `KEY ''` attach, make no check.

The key-storage **mechanism** differs by port, an owner-only `db.key` file on Rust
(Windows/Linux), a Keychain item on Apple, as does FIPS provider (OpenSSL on
Rust, CommonCrypto on Apple) and RAM-swap protection (the Rust resident daemon
calls `mlockall`; the Apple port relies on macOS's encrypted virtual memory, so
no `mlock` is needed). These are approved port divergences; the result (a
per-estate-keyed, whole-file-encrypted estate) is identical. See the whole-file encryption contract.

**The SQLite open entry point (R-261, K-422; R-272, K-463).** Every
production SQLite open in PersistenceKit goes through one entry point per port:
Swift `SQLiteOpen.sqliteOpenV2` (PersistenceKitSQLite) and Rust
`sqlite_open_v2`, both routing to EstateEncryption's recorded-initialisation
entry point. The production sites are Swift `SQLiteConnection.init`,
`SQLiteConnection.reopen` and `SQLiteConnection.reopenAfterGeometrySwap`,
including the geometry-normalisation open, and Rust `SqliteShard::create` and
`SqliteStorage::new`, plus the admission open of B-35 in both ports
(Swift `SQLiteStorage.admit`, Rust `SqliteStorage::admit`). The admission open
opens read-write without the create flag (Swift
`SQLITE_OPEN_READWRITE | SQLITE_OPEN_FULLMUTEX`, Rust
`SQLITE_OPEN_READ_WRITE | SQLITE_OPEN_NO_MUTEX | SQLITE_OPEN_URI`). Every test
open routes through the entry point as well,
and the four `sqlite3_auto_extension` test registrations record the process's
initialisation through it before they register.

When the process's first `sqlite3_initialize()` failed, a PersistenceKit storage
open refuses before any handle or connection exists with the typed case
`StorageError.sqliteInitializeFailed(rc: Int32)` (Swift) or
`StorageError::SqliteInitializeFailed { rc: i32 }` (Rust). The `rc` payload is
SQLite's recorded return code, not a value parsed from the message. Both cases
are appended last to their public enums. Swift's description and Rust's Display
are byte-equal to EstateEncryption's pinned text, with no prefix:
`SQLite failed to initialise in this process (rc=<rc>); every open routed through sqliteOpenV2 is refused until the process restarts, and nothing was opened`.
This case has no `backend error: ` prefix.

**StorageError text.** Every `StorageError` case renders one text in both ports:
Swift `description` (`StorageError` conforms to `CustomStringConvertible`, used by
`String(describing:)`, interpolation and `print`) equals Rust `Display`, case for
case. The text is Rust's `Display` wording (`backend unavailable: <reason>`,
`schema mismatch: expected v<expected>, got v<actual>`, and so on for every case).
A string the text shows in quotes is written by EstateEncryption's quoter,
`quotedForDisplay` / `quoted_for_display` (ESTATEENCRYPTION_SPEC 7.1): the quoter
supplies the quotes and writes a `"` inside the string as `\"`, so a quoted payload
has one reading (ADR 0301). A nested enum shows one name both ports print; neither
port uses Rust `Debug` or Swift reflection in this text. One shared vector,
`Tests/Conformance/storage_error_text.tsv`, pins every case's text in both ports
(ADR 0296); a new case adds its row. Consumers match the case and read its payload;
the text is for people, not for parsing.

**StorageError class.** Each `StorageError` case has a payload-free class: the
`StorageErrorClass` case of the same name, read with Swift `StorageError.errorClass`
or Rust `StorageError::error_class()`. The mapping is one exhaustive switch in each
port with no default arm, so a new `StorageError` case adds its class case and both
mapping arms in the same change. The class is `Equatable`, `Hashable` and `Sendable`
in Swift and `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq` and `Hash` in Rust. A
consumer that records which storage failure happened, without its payload, keeps the
class (ADR 0300).

Swift `SQLiteOpen.sqliteOpenV2` itself throws the typed `StorageError`, with no
EstateEncryption error type in its public surface. Swift's storage, reopen and
geometry paths propagate that case without wrapping it. Rust's entry point is
a PersistenceKit function in `encryption` and at the crate root:

```rust
pub fn sqlite_open_v2<P: AsRef<Path>>(path: P, flags: rusqlite::OpenFlags) -> StorageResult<rusqlite::Result<rusqlite::Connection>>
```

Its outer `Err` is `StorageError::SqliteInitializeFailed { rc }` on the recorded
refusal, mapped through the one `estate_encryption_error` mapper (review finding F-2);
any other EstateEncryption error becomes `BackendError { underlying }`. The
inner result is exactly rusqlite's open result, unchanged for the caller to map.
PersistenceKit's own Rust storage opens call this function and propagate its
outer `StorageError`. Both ports' entry points therefore carry the typed
`StorageError` refusal, with no error-type divergence. The `estate_migration`
wrappers share that mapper; every other migration error there remains
`BackendError { underlying }`. The R-78 mint scan has the separate
non-initialisation-error posture stated above: `backendUnavailable` /
`BackendUnavailable`. Rust raw-connection helpers' `refusal()` carries
`e.to_string()` in its rusqlite error, so this case reaches that message as the
same pinned text, without a `backend error: ` prefix.

The caller has no handle to close and does not retry: every later routed open
in the process is refused until restart. A refused shard open leaves its claimed
shard file zero bytes, because the name is claimed before the open in both ports;
a refused estate open creates nothing at the estate path. This contract is MAJOR
(R-272): the new case extends an exhaustive public enum (Rust has no
`#[non_exhaustive]`), Swift's open entry point changes its thrown error type,
and Rust's public open signature changes its outer error type to `StorageError`.
Consumers match the case and read `rc` rather than classify the message; Rust
callers also handle the unchanged inner rusqlite result.

Coverage (R-272): the shared rc-21 vector pins the description/Display in both
ports. Swift drives the typed refusal end to end through EstateEncryption's
test seam. Rust covers the error mappers, the rc-21 Display vector and a healthy
open through the PersistenceKit function with its outer error typed
`StorageError`. Both ports expose the test-gated initialisation forward in § 3,
which makes EstateEncryption's seam reachable from PersistenceKit's test-support
feature. Rust's routed-open vectors exercise this forward. Rust's
`storage_open_is_refused_after_a_failed_initialisation` twins Swift's
`storageOpenIsRefusedAfterAFailedInitialisation` through `SqliteStorage::new`:
two opens under one seam assert the typed rc-21 refusal, its pinned text and no
estate file, sidecars or `db.key`. Rust's
`read_only_open_is_refused_after_a_failed_initialisation` twins Swift's
`readOnlyOpenIsRefusedAfterAFailedInitialisation` through `sqlite_open_v2`, and
`ensure_install_key_preserves_sqlite_initialisation_refusal` twins Swift's
`loadOrCreateKeyPreservesSQLiteInitialisationRefusal` through
`ensure_install_key`. Swift's connection reopen and geometry reopen refusal
tests (`connectionReopenIsRefusedAfterAFailedInitialisation`,
`geometryReopenIsRefusedAfterAFailedInitialisation`) have no Rust twins because
Rust has neither path (PERSISTENCEKIT_INTERFACE § 7, rows "Reopen after close"
and "Reopen after geometry swap"; S-382 item 3). Swift's custody
`createFirstKeyPreservesSQLiteInitialisationRefusal` has no Rust twin: Rust's
`create_install_key` returns EstateEncryption's `MigrationError`, not
`StorageError`, an error-type difference recorded as open (S-382 item 3).

**The SQLite open setting (K-535, S-44).** Every SQLite connection PersistenceKit opens has SQLite's double-quoted-string fallback off: `SQLITE_DBCONFIG_DQS_DML` and `SQLITE_DBCONFIG_DQS_DDL` are both set to 0. The setting is applied immediately after the entry point above returns, before the key pragma or any SQL. The sites are Swift `SQLiteConnection.init`, `SQLiteConnection.reopen` and `SQLiteConnection.reopenAfterGeometrySwap`, which set it through the C target `PersistenceKitSQLiteConfig` (a non-variadic wrapper over `sqlite3_db_config`, since Swift cannot call the variadic function), and Rust `SqliteShard::create` and `SqliteStorage::new`, which set it through rusqlite's `set_db_config`. The admission open of B-35 set it the same way in each port, before `PRAGMA key`. A failure to set either flag fails the open with `StorageError.backendError(underlying:)` (Swift) or `StorageError::BackendError { underlying }` (Rust). The setting changes how unresolved names read; B-31 states that rule.

**The SQLite cache size and temp store.** Two `EstateConfiguration` options tune each SQLite connection: `sqliteCacheSize` / `sqlite_cache_size` and `sqliteTempStore` / `sqlite_temp_store` (INTERFACE, `EstateConfiguration`). The PostgreSQL and InMemory backends ignore them. Every connection that runs the setup pragmas applies them after its existing setup steps: the ordinary open (Swift `SQLiteConnection.init`, Rust `SqliteStorage::new`), writable or frozen activation of an admitted storage (B-35), Swift's reopen after `performMaintenance` (`SQLiteConnection.reopen`) and after the geometry swap (`SQLiteConnection.reopenAfterGeometrySwap`), and the shard connection (Swift `SQLiteShard`, Rust `SqliteShard::create`). When the cache size is set, `PRAGMA cache_size = <n>` runs with the value verbatim, by SQLite's convention: positive is pages, negative is KiB. Then, when the temp store is `memory` / `Memory`, `PRAGMA temp_store = MEMORY` runs. Unset (nil / `None`, `sqliteDefault` / `SqliteDefault`) issues neither PRAGMA, which is the behaviour without these options: `PRAGMA cache_size` reads SQLite's default -2000 and `PRAGMA temp_store` reads 0. Both engines are compiled with `SQLITE_TEMP_STORE=2` (the SQLCipher package's `Package.swift` and its `rust/build.rs`), so temporary tables and indices are already held in memory by default; `memory` sets the same placement explicitly on the connection, after which `PRAGMA temp_store` reads 2. On these builds it does not change where temporary data is held. An admitted storage that is not activated runs neither PRAGMA. Rust has no reopen path: its maintenance keeps the same connection, so the settings stay in force. The Rust tests read both settings back through the test seams `SqliteStorage::pragma_i64` and `SqliteShard::pragma_i64` (`PRAGMA <name>` on that connection; compiled only under `cfg(test)` or the `test-support` feature).

**B-12b (per-backend at-rest coverage):** the at-rest mechanism is NOT uniform
across backends, whole-file encryption is intrinsically a SQLite (embedded-file)
concept. The Mode 2 content seam is wired in the SQLite and PostgreSQL backends
(both ports); InMemory stores plaintext.

- **SQLite**: Mode 3 (whole-file SQLCipher) protects schema and content; Mode 2
  (per-row AEAD) is also available. The structure-protection guarantee.
- **PostgreSQL**: content is encrypted by the client via **Mode 2** (per-row
  AEAD) before the value reaches Postgres, so the bytes are ciphertext at rest in
  the database regardless of the server. Wired on both ports: the per-row AEAD
  seam lives in PersistenceKit core and `PostgreSQLRowStore` applies it on
  every write verb (insert, upsert and update) with the content/keyID
  invariant asserted beneath it on each. Deployment
  TDE / TLS / RBAC are defense-in-depth, not the primary answer; the
  schema/structure is the server's, the data is ours to encrypt.

  Protected columns are TEXT on PostgreSQL. A sealed envelope bound for a
  protected column is stored as text: `\x` followed by the envelope in
  lowercase hex. A column the schema declares, regular or generated, with a
  non-text type gets the envelope unchanged. Lowercase hex keeps the
  envelope's byte order under `COLLATE "C"` (B-4). No column type changes and
  no migration runs. Both ports bind the same text.

  On read, on SQLite and PostgreSQL in both ports, a protected column on a row
  whose `keyID` matches the estate's key opens when it holds the envelope as a
  blob, or as text in exactly this form: `\x`, then an even-length run of
  lowercase hex that decodes to at least 28 bytes (the 12-byte nonce and the
  16-byte tag). Any other value passes through unopened.

  Known limits:
    - An update's change record takes its values from `RETURNING`, so a
      protected column there shows the stored hex text. Insert and upsert
      change records carry the sealed blob.
    - A plaintext value in a protected column that is exactly in the sealed
      text form, on a row whose `keyID` matches, fails to open and the read
      fails. SQLite reads behave the same.
    - Such a row fails the whole query or scan, as any decrypt failure does.
      That includes the skip-corrupt queries and the inventory and snapshot
      captures.
    - A Swift PostgreSQL Mode 2 row whose envelope was bound as bytea under
      `bytea_output = escape` holds escape text, which does not open as a
      sealed value. A row bound as bytea under hex output holds the sealed
      text form and opens.
- **InMemory**: the in-memory store holds content **encrypted** (the same Mode 2
  AEAD seam) so a memory dump, debugger, or swap yields ciphertext, plus RAM
  hardening (no-swap / `mlock`, zero-on-free). (Currently plaintext: to build.)

Mode 2 (per-row AEAD) is the cross-backend content-encryption mechanism that
works on SQLite AND PostgreSQL. Mode 3 (whole-file SQLCipher) is SQLite-only
(both Swift and Rust ports). See the whole-file encryption contract (Backend coverage).

**Residuals (accepted, ruling R-63):** under Mode 2 the content-derived tables
without a `keyID` are written in the clear: `corpus_documents.text` and
`.dense_text`, and, per the security review, `kg_facts` (subject, object, evidenceQuote),
chunks, vectors, FTS indexes, derivation results and diary. This is accepted
while nothing selects Mode 2: no app, CLI or kit outside PersistenceKit does,
and under Mode 3 these tables are encrypted with the file. Before any product
offers Mode 2, every one of them is sealed through `mootx01 upgrade`, in the
same change that turns Mode 2 on, or recorded here as a deliberate exemption.

**B-12a (cross-port at-rest format parity, Mode 2 only):** for Mode 2
(RowEncryption), the Rust SQLite backend encrypts a table's protected
columns at rest using AES-GCM-256, `content`, `ssc_facts` and `subject` on
`drawers` (schema 19; the `distilled` column was removed in that version) and
`value` on GeniusLocusKit's `estate_preferences` (the estate preferences,
including the Jev judge's API key; 1.39.0): mirroring the Swift
`SQLiteBackend.encryptedForWrite`/`decryptedForRead` seam exactly. The
stored envelope layout is `[12-byte nonce][16-byte GCM tag][ciphertext]`
on both ports. A Mode 2 column value encrypted by the Swift port can be
decrypted by the Rust port, and vice versa. The nonce is
cryptographically random per encryption (via `OsRng` in Rust, via
`AES.GCM.Nonce()` in Swift); nonce reuse is never permitted. The
`assertContentKeyIDInvariant` / `assert_content_key_id_invariant` guard
on both ports ensures no write verb on a Mode 2 estate can store plaintext
in a protected column. The guard tests the VALUE'S TYPE, not the presence
of a sibling `keyID`: ciphertext is a blob, so non-empty text in a
protected column means the seam did not run, whether or not the row also
carries a keyID. Acceptable states are blob, null/absent, and empty text
(the erasure-scrub exemption). The guard sees the value before it is bound;
PostgreSQL then stores the blob as text in a TEXT column (B-12b).

Mode 3 (FullDatabase) is deliberately NOT cross-port byte-compatible: both
ports use SQLCipher whole-file encryption but on different crypto backends
(OpenSSL FIPS on Rust, CommonCrypto on Apple) and never share a physical
file. Parity for Mode 3 is behavioral (the rows retrieved are identical
across ports) not on-disk byte identity. See B-12.

**B-18 (dataset store operations):** `DatasetStore` is the sixth sub-store on
`Storage`, accessed through `storage.datasetStore` / `storage.dataset_store()`.
It reuses `StoragePredicate`, `OrderClause`, and `TypedValue`: no new
query language. All identifier validation, collation, PK pre-sort, and
float-statistics rules are governed by I-23 through I-27.

- `createDataset(id:schema:indexes:)` / `create_dataset`: creates the backing
  table with `CREATE TABLE IF NOT EXISTS` semantics. Idempotent: a second call
  with the same `id` is a no-op. Column names in `schema.columns` and index
  column names are validated (I-24) before any DDL; an invalid name throws
  `StorageError.invalidIdentifier` and aborts the operation.
- `appendRows(id:rows:)` / `append_rows`: bulk-inserts rows in one
  transaction so all rows land in one atomic write (inside the caller's own
  open transaction, a nested level of it; B-2a). Pre-sorts by `primaryKeyColumn` when declared (I-26). Column
  names in each row dict are validated (I-24).
- `queryRows(id:predicate:orderBy:limit:offset:columns:)` / `query_rows`:
  column-projecting predicate query. `columns` nil or empty returns all columns.
  A non-empty list naming a column the dataset does not declare fails the whole
  read with `undeclaredColumn` (I-3b, S-190), on every backend in both ports.
  The order of work is fixed: identifier syntax is checked first, for the table
  and then each column (`invalidIdentifier`, I-21); the declared set is then
  resolved; and the declaration check runs before the row SELECT. Resolving the
  declared set is schema discovery, and it precedes the check: SQLite reads the
  table's catalog (`PRAGMA table_info`), and PostgreSQL may derive the schema
  from `information_schema` first. So no row is read for an undeclared name, but
  catalog statements may run before the refusal. The declared set is: on SQLite,
  the dataset table's catalog columns, which `createDataset` creates from
  exactly the schema's columns; on PostgreSQL, the dataset schema's columns,
  excluding the internal `__ds_pk`; on InMemory, the columns given at
  `createDataset`. A PostgreSQL or InMemory dataset with zero declared columns
  refuses every non-empty projected name, in both ports. A full read of it
  (`nil` or an empty list) is not refused. SQLite cannot create a zero-column
  dataset. A dataset that does not exist gets no declaration check; each
  backend's existing behaviour applies.
  TEXT ordering uses BINARY collation (I-25). On InMemory, ORDER BY uses the
  dataset sort order (I-26) in both ports, and pagination and projection
  apply after the sort. A negative `limit` (Swift; Rust's is unsigned) means
  no limit, as SQLite reads `LIMIT -1`.
- `columnStats(id:column:)` / `column_stats`: per-column aggregate statistics
  computed in SQL: `COUNT`, `COUNT(DISTINCT …)`, `MIN`, `MAX`, NULL count.
  Float `min`/`max` values for REAL columns use `TypedValue.float(Double)` /
  `TypedValue::Float(f64)`: never f32 (I-27).
- `dropDataset(id:)` / `drop_dataset`: drops the backing table with
  `DROP TABLE IF EXISTS` semantics. A no-op if the table does not exist.
  The caller is responsible for the estate handle tombstone (LocusKit, MX-TAB-4).

Every shipped backend provides a dataset store, in both ports:
`SQLiteStorage` / `SqliteStorage`, `InMemoryStorage`, and
`PostgreSQLStorage` (returns a `PostgreSQLDatasetStore` built on the
storage's pool, no connection checked out until an operation runs) /
`PostgresStorage` (returns a `PgDatasetStore`). The protocol default
`Storage.datasetStore` / `Storage::dataset_store()` throws
`StorageError.featureGated("datasetStore")`; only a conformer that does not
provide its own store (a third-party conformer) inherits it.

**B-19 (change origin tag):** Every `TableChange` emitted by a backend carries
an `origin: ChangeOrigin` field (`ChangeOrigin` / `change_origin::ChangeOrigin`
in Rust) that identifies whether the triggering write was a local user-initiated
write (`.local` / `Local`) or a write performed during inbound sync application
(`.syncApply` / `SyncApply`).

- All ordinary write paths (`insert`, `upsert`, `update`, `delete` on every
  backend) emit `origin: .local` / `ChangeOrigin::Local`.
- Three sync-tagged write methods, `insertSync`, `upsertSync`, `deleteSync`
  (Swift) / `insert_sync`, `upsert_sync`, `delete_sync` (Rust), emit
  `origin: .syncApply` / `ChangeOrigin::SyncApply`. All three are protocol
  requirements with default implementations that delegate to the ordinary write
  paths (safe for non-sync conformers; the origin override is in the backend
  implementations that ConvergenceKit's `applyInbound` calls).
- `CachingRowStore` delegates `insertSync` / `upsertSync` / `deleteSync` to its
  backing store and applies identical cache-invalidation logic, preserving the
  origin tag through the caching layer.
- The `origin` field enables ConvergenceKit's outbound observer to discard
  `applyInbound` writes and prevent the multi-device echo loop (CONVERGENCEKIT_SPEC I-10, no-echo). Observers uninterested in origin may ignore the field.

**B-20:** Every `TableChange` emitted by
the InMemory and SQLite backends carries a `changedColumns: Set<String>?`
(`changed_columns: Option<HashSet<String>>` in Rust) field that identifies
which columns actually changed in the write. The contract per operation:

- **insert:** `changedColumns` = `Some(Set(values.keys))`, all written columns.
  No pre-existing row exists; every column in the insert dict is "changed" from
  the nothing that was there before.
- **update:** `changedColumns` = `Some(columns where newValue != oldValue)`,
  only the columns whose value actually changed relative to the stored row before
  the UPDATE. A value present in the SET clause but equal to the stored value is
  NOT included. The backend performs a pre-read (O(1) in InMemory, old row
  already in memory; O(1) in SQLite, `SELECT` by primary key before `UPDATE`)
  to compute the diff.
- **upsert (insert path):** `changedColumns` = `Some(Set(values.keys))`, same
  as insert; no pre-existing row. The pre-read (`SELECT` by conflict columns)
  confirms the row is absent.
- **upsert (update path):** `changedColumns` = `Some(columns where newValue !=
  oldValue)`: diff against the pre-existing row, same as update.
- **delete:** `changedColumns` = `nil` / `None`, delete tombstones carry no
  column-level granularity; the row is gone.

Update `values`, when available, carries the statement's post-update row
(S-245, S-298). InMemory carries the merged row. SQLite carries the row
`RETURNING *` yields, decoded as the read path decodes it. Each pre-read row is
paired to a returned row by agreement on the columns the statement does not
write and that are not generated, with names compared ASCII case-insensitively.
A row whose agreement class has no returned row, or whose class has differing
returned rows or an undecodable returned row, carries `values` nil. The change
is still emitted with its key and `changedColumns`, subject to the key decode
rule. PostgreSQL carries the declared columns plus the key column from `RETURNING`
on pooled and transaction paths; a table with no declaration carries only its key
column. A returned row that does not decode carries `values` nil. Values are in
stored form: protected columns are sealed, as on insert. `values` is the
statement's row, which is what `RETURNING` yields; writes made by triggers are
not in it. Triggers and foreign-key actions (for example a self-referencing
`ON UPDATE CASCADE`) installed by custom migration SQL that suppress or rewrite
rows of an observed table are outside the observer contract (S-298, S-305): no
observer guarantee holds for those rows, their `values` may be nil, and the
write is not refused.

**An update nobody observes (SQLite, both ports).** The pre-read, `RETURNING *`
and the pairing above exist only to build each row's `TableChange` in full.
When no subscription would receive an update of the table at its statement,
the SQLite backend skips them. That means no subscription names the table with
the `update` event, and no all-tables subscription exists: none exists while
caching is disabled (I-11) and nothing else observes. The backend then runs one
`UPDATE ... RETURNING <key column>` and returns the count of rows returned
(B-5). It keeps those keys with the write's pending changes, as the full path
keeps its changes. The rows it writes and the count it returns are those of the
full path, on the pooled store and inside a transaction block alike.

Delivery still reads the registry when the write commits (at `COMMIT` inside a
transaction block), so B-11 holds unchanged. A subscriber whose `observe`
returned before the commit receives one `TableChange` per kept key, with
`values` nil and `changedColumns` nil, the conservative change B-11 already
allows (IncrementalReplication re-scans the table on it). When no such
subscriber exists at the commit, nothing is built. A table with no key column
emits no update change on either path.

A stored cell the pre-read cannot decode refuses the full path's update with
`corruptStoredValue`, because the change cannot be built. An update that skips
the pre-read does not read that cell and applies. InMemory and PostgreSQL are
unchanged: InMemory's pre-read is the row it already holds, and PostgreSQL does
no pre-read. `upsert` with conflict columns keeps its pre-read, which also decides between insert and
update.

IncrementalReplication marks a table for re-scan when an update's
`changedColumns` is nil or names a primary-key column, compared ASCII
case-insensitively. Otherwise a change carrying every primary-key column records
row dirt; absent or incomplete primary-key values mark the table for re-scan.
A table without a declared primary key is unresolvable.

The PostgreSQL backend always emits `changed_columns: None` (conservative /
backward-compatible); pre-read diff is not implemented there.

Consumers that do not use `changedColumns` may ignore the field: the field is
additive and does not change existing `TableChange` semantics. ConvergenceKit
uses `changedColumns` for two behaviors: (1) mixed-column storm-kill
precision, when `changedColumns` is present and every changed column is in the
excluded-columns set, the outbound change is dropped even if non-changed sync
columns survive the projection strip; (2) fieldLevelLWW stamp precision, only
the columns in `changedColumns` receive a new column-level HLC stamp in the
outbound `SyncRecord`, preventing false HLC advancement on unchanged columns.

**B-21 (PostgreSQL fingerprint, array and JSON binds):** both ports bind these
values identically, pinned by the shared fixture
`Tests/Conformance/postgres_bind_values.tsv` (Swift
`PostgreSQLBindValuesTests`, Rust `postgres::bind_value_tests`).
- **Fingerprint.** It binds as its 32 wire bytes: `block0` through `block3`,
  each as 8 little-endian bytes. This is Swift `postgresFingerprintBytes` and
  Rust `Fingerprint256::wire_bytes`, the layout the SQLite BLOB uses. It reads
  back through `Fingerprint256::from_wire_bytes` / the 32-byte unpack.
- **SQLite fingerprint.** SQLite stores a fingerprint as the same 32 wire bytes
  in a BLOB, in both ports: Swift through `Fingerprint256.wireBytes` and
  `init(wireBytes:)`, Rust through `wire_bytes` and `from_wire_bytes`, the
  SubstrateTypes wire format. A 32-byte BLOB in a column declared fingerprint
  reads back through them; a BLOB of another length reads as a blob. No other
  byte order is stored by any backend (C-7a; ADR 0232; status: not built, Swift
  SQLite still writes and reads each block big-endian).
- **Array.** It binds as text: a compact JSON array.
  - Swift writes it with Foundation `JSONSerialization` (`postgresArrayJSONText`).
    Rust reproduces those bytes (`array_json_text`).
  - Null, bool, int and bitmap elements are JSON literals.
  - A finite float is C `%.17g`, so 0.1 prints as `0.10000000000000001`, 1e20 as
    `1e+20` and -0.0 as `-0`. A non-finite float is null. JSONSerialization would
    otherwise raise an exception no Swift caller can catch.
  - Text is escaped `\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t`, and other C0
    controls as lowercase `\u00xx`. DEL and non-ASCII characters are raw UTF-8.
  - A UUID is its uppercase hyphenated string.
  - A timestamp is the I-3 text writer's output.
  - Blob, json, hlc, fingerprint and nested array elements are null.
- **Platform.** The Swift text is Foundation's on Darwin; the fixture is a
  Darwin conformance claim.
- **Column type.** Swift and Rust both bind the array as TEXT. Into a TEXT
  column both store it. Into a JSONB or BYTEA column both fail: PostgresNIO
  sends text that the server refuses to assign, and rust-postgres refuses the
  parameter type client-side. The error text differs.
- **Live check.** Rust reads both kinds back live
  (`tests/postgres_storage_parity/reads.rs`, `postgres_fingerprint_and_array_read_back`):
  the fingerprint as the same `Fingerprint`, the array as its JSON text from a
  TEXT column. The unit gate is the bind seam: the bytes `to_param` hands the
  driver.
- **JSON.** It binds as its text. Into a JSONB parameter that is JSONB's
  binary form, version byte 1 then the UTF-8 text (Swift `PostgresJSONB`,
  Rust `JsonParam`).
  - Neither port binds JSON as a TEXT-typed or BYTEA parameter: PostgreSQL has
    no assignment cast from either to JSONB, so such a write fails.
  - Into a TEXT column the stored text differs: Swift's JSONB parameter is cast
    to the server's normalised text (`{"a": 1}`), and Rust writes the text as
    given (`{"a":1}`). No kit writes a `json` value into a TEXT column.
  - Bytes that are not UTF-8 are refused before the statement runs
    (`backendError` / `BackendError`), never replaced. Inside a transaction
    block the refusal ends the block in both ports, as a failed statement
    does (B-2c; live gates `liveRefusedJSONBindEndsTheTransactionBlock`,
    `postgres_refused_json_bind_ends_the_transaction_block`). The server
    refuses UTF-8 text that is not JSON.
  - JSONB stores a parsed value: what reads back is the server's text
    (spacing, key order, the last of duplicate keys), not the bytes written.
    SQLite stores the bytes as written.
  - Live gate: Swift `PostgreSQLStrictReadTests.liveJSONWritesThroughTheRowStoreAndReadsBack`,
    Rust `postgres_json_writes_through_the_row_store_and_reads_back` and the
    CorpusKit bundle filing `bundle_files_and_reads_back_on_postgres`.

**B-22 (bounded IN lists):** a `StoragePredicate.in` list is bound as one
statement variable per value, and SQLite refuses a statement that binds more
variables than its `SQLITE_MAX_VARIABLE_NUMBER` (32,766 in current builds, 999
in older ones) with a `StoreUnavailable("backend error: too many SQL
variables")` for the whole call. A caller whose list is supplied by the caller
or sized by the data therefore reads, updates or deletes through the bounded
IN-list helpers (`InList.chunkSize` / `IN_LIST_CHUNK_SIZE` = 900 values per
statement; `RowStore.queryIn` / `updateIn` / `deleteIn` in Swift,
`query_in_chunks` / `update_in_chunks` / `delete_in_chunks` in Rust). The
helpers split the list, AND each chunk with the caller's extra predicate, and
merge the results; the answer equals the one an unbounded statement would
give. Rows come back chunk by chunk, so the order across chunks is
unspecified and a caller that needs an order sorts the merged rows. The list
must be distinct. A `NOT IN` list cannot be split (every exclusion must hold in
one statement) and is applied in memory by the caller when it exceeds the bound.
Both ports agree on the bound and on the merged result.

**B-23 (SQLite transaction gate):** a SQLite estate has one connection, so
one transaction owns it at a time and every other writer queues behind it.
Swift: callers wait first-in first-out with no time limit, because a holder
that is still working is making progress and a fixed interval refused a bulk
import behind a busy encode drain; a cancelled waiter leaves the queue. A
block that re-enters `transaction` (or an inventory snapshot) on its OWN
backend can never be granted, so it is recognised through the task that runs
the block (child tasks inherit it, a task that outlives its transaction or a
detached task does not) and fails at once with
`transactionConflict("nested transactions not supported …")`. A plain
write from another task does not queue for the gate: it waits until the open
transaction ends and then runs on its own (B-2a). Rust: a thread that does
not own the open bracket blocks until the owner's bracket closes, with no
time limit; the owning thread re-enters as a savepoint. Both ports leave
callers to keep a transaction short: an import writes in bounded windows
(VAULTKIT_SPEC B-10). Before either activation, an admitted storage (B-35) refuses
a transaction with `backendError` / `BackendError` without running its block.
Frozen activation permits read-only transactions.

**B-24 (WAL checkpoint brackets: bulk-write and deferred):** SQLite
checkpoints, and fsyncs, from inside whichever commit pushes the WAL past
its auto-checkpoint threshold (1,000 pages by default). Two brackets on
`Storage` raise that threshold for their body, both ports:
- `withBulkWrites(_:)` / `with_bulk_writes`: inside the bracket the
  threshold is the enclosing deferred bracket's `walPages`, else
  `SQLiteConnection.bulkWriteWALPages` / `BULK_WRITE_WAL_PAGES` = 32,768
  pages (about 128 MB at 4 KB pages). It is a bound, not a switch: SQLite
  still checkpoints once the log passes it and the next write restarts the
  log, so the WAL file never holds more than the bound plus one transaction
  however long the pass runs. When the outermost bulk bracket closes, on
  success and on failure, the resting threshold returns and one
  `wal_checkpoint(TRUNCATE)` runs, returning the WAL file to zero bytes.
  While another task's (Swift) or thread's (Rust) transaction is open on
  the same storage, that checkpoint and the threshold restore wait for it
  to end, as a plain write does, and run after its COMMIT or ROLLBACK.
- Durability opt-in: `withBulkWrites(options:_:)` / `with_bulk_writes_options` take a
  `BulkWriteOptions` whose `relaxesDurability` / `relaxes_durability` is false by default. With it
  false, and through `withBulkWrites(_:)` / `with_bulk_writes`, the bracket is exactly the one
  above. With it true on the outermost bracket, SQLite reads the write connection's
  `PRAGMA synchronous`, sets it to OFF for the bracket, and restores the value it read when the
  bracket closes: on success, on failure and, in Rust, when a panic unwinds out of the body. The
  restore runs first; the threshold restore runs after it whatever it did; the closing
  `wal_checkpoint(TRUNCATE)` runs only when the restore succeeded, at the restored level, and is
  skipped when it failed, so no checkpoint runs at OFF outside the bracket. A restore that fails
  is reported by the close: on success the call fails with `backendError` / `BackendError`
  naming the restore; on failure it names the restore with the body's error appended. The restore then stays pending: the
  saved value is cleared only once a restore succeeds. While it is pending and no opted-in
  bracket is open, the per-write admission check (B-35) retries it before every write,
  transaction start, bracket or window entry and maintenance call; a failed retry refuses the
  operation with `backendError` / `BackendError`, its text naming the pending synchronous
  restore, and nothing is written. So no write outside an open opted-in bracket runs at
  synchronous OFF. A transaction's start runs the same check, right before its BEGIN, so a
  transaction never begins while a restore is pending, and a restore never becomes pending
  inside one (the opted-in entry is refused in the caller's own, and the close waits out other
  tasks' or threads'). While a
  restore is pending, SQLite's checkpoint on close is off (it returns once a restore succeeds),
  so closing or dropping the storage runs no checkpoint at OFF; an explicit close retries the
  restore once first. An opted-in entry
  also retries first, so it reads the true level. A failed opted-in entry leaves the depth and
  the threshold as they were and restores synchronous; a failed rollback restore stays
  pending, as above. The opted-in entry waits, as a
  plain write does, for another task's (Swift) or thread's (Rust) open transaction to end, because
  SQLite does not change the safety level inside a transaction; opened inside the caller's own
  transaction it fails with `backendError` / `BackendError` before the body runs, at the
  `PRAGMA synchronous = OFF` step, so the level is the one it found. Only the outermost
  bracket's options count: brackets nested in an opted-in one run at
  OFF and leave the restore to it, and an opt-in on a bracket nested in a durable one is ignored.
  With synchronous OFF, an OS crash or power loss during the bracket can lose transactions
  committed inside it, and SQLite does not promise the database file comes through intact; an
  application crash alone loses nothing committed. InMemory and PostgreSQL, which have no such
  pragma, and any conformer that does not override the call, ignore the option and run the
  bracket `withBulkWrites(_:)` / `with_bulk_writes` runs (the protocol and trait default): the
  option permits relaxing and never requires it.
- `withDeferredCheckpoints(walPages:_:)` / `with_deferred_checkpoints`:
  the automatic checkpoint fires only once the WAL holds `walPages` pages,
  so one checkpoint folds many steady commits and a page rewritten by
  several of them is copied once. The default threshold returns when the
  outermost deferred bracket closes, also on failure.
- On-demand checkpoint: `checkpointWAL(mode:)` / `checkpoint_wal(mode)` runs one `PRAGMA wal_checkpoint(PASSIVE|TRUNCATE)` on the storage's connection and returns its row as SQLite gives it, as `WalCheckpointResult` (`busy`, `log`, `checkpointed`): busy is true when a reader or the writer kept the checkpoint from finishing, log is the frames in the WAL, checkpointed the frames moved back into the database file. `passive` / `Passive` never waits (SQLite calls no busy handler): it checkpoints what it can beside readers and a writer, also a writer on another connection to the same estate, and reports the rest as not yet checkpointed. `truncate` / `Truncate` waits up to the connection's busy timeout for readers and the writer; when it gets through (busy false) it has checkpointed every frame and truncated the `-wal` file to zero bytes. The call writes no rows and takes no write turn. Inside an open bulk-write or deferred-checkpoint bracket it runs without changing either bracket's depth or the threshold it set, and it neither opens nor closes a bracket. While a transaction is open on the storage (any task or thread) it is refused with `backendError` / `BackendError` naming the call, and the transaction is unaffected. A failing PRAGMA fails as the backend's other PRAGMA failures do. Backends with no write-ahead log (InMemory, PostgreSQL) answer `WalCheckpointResult.noWAL` / `WalCheckpointResult::NO_WAL` (busy false, log -1, checkpointed -1, SQLite's own answer on a database not in WAL mode) through the protocol and trait default; a wrapping storage must forward the call. The bulk bracket's closing `wal_checkpoint(TRUNCATE)` and physical maintenance's checkpoints are unchanged.
- Journal size limit: every connection setup sets `PRAGMA
  journal_size_limit` to `SQLiteConnection.journalSizeLimitBytes` /
  `JOURNAL_SIZE_LIMIT_BYTES` = 67,108,864 bytes (64 MiB), both ports: the
  ordinary open, either activation, a merge shard's open and, in Swift, every
  reopen of the connection. The automatic checkpoint is passive: it copies
  frames into the main file and lets the next write restart the log from
  its start, but never shrinks the `-wal` file, so with no limit the file
  keeps its high-water size. With the limit, when the first write after a
  checkpoint restarts the log and commits, SQLite truncates the file to
  64 MiB (a transaction larger than that keeps its own size). It cannot
  shrink a log that a reader still holds, since no restart happens then.
  64 MiB is 16 times the resting log (1,000 pages, about 4 MB at
  4 KB pages), so an ordinary checkpoint cycle never truncates and regrows
  the file. The trade-off: an idle log keeps up to 64 MiB of disk, and a
  bulk pass at its 128 MB bound is cut to 64 MiB at each restart and grows
  again. `wal_checkpoint(TRUNCATE)` (the end of a bulk bracket, physical
  maintenance) still empties the file. No bracket or maintenance step
  changes the limit. An admitted storage (B-35) runs no setup, so its
  limit is SQLite's default (-1, unlimited) until either activation.
- Nesting: brackets of each kind nest and only the outermost sets and
  restores the threshold (and an opted-in synchronous level). A bulk bracket
  opened inside a deferred bracket takes the deferred bound; a deferred
  bracket opened inside a bulk bracket leaves the bulk bound in place.
- Invariants: committed transactions are exactly as durable as outside a
  bracket (they live in the WAL), unless the caller opts out of durability
  (above); readers on other connections are never blocked (the automatic
  checkpoint is passive); the WAL stays bounded.
- Backends with no write-ahead log (InMemory, PostgreSQL) run the body
  unchanged (the protocol default).
- An admitted storage (B-35) refuses both brackets (`withBulkWrites`, with or
  without options, and `withDeferredCheckpoints` / `with_bulk_writes`,
  `with_bulk_writes_options` and `with_deferred_checkpoints`, the on-demand checkpoint `checkpointWAL(mode:)` / `checkpoint_wal`), as it does the
  index-drop window of B-36, with
  `backendError` / `BackendError` until `activate()`, and physical
  maintenance (§ 11) with `backendError` in Swift and
  `MaintenanceError::BackendFailure` in Rust.

**B-25 (literal predicates and partial indices):**
`StoragePredicate.literal(p)` / `StoragePredicate::Literal` selects the
same rows as `p` on every backend. SQLite and PostgreSQL compile it with
`p`'s values written into the statement as literals (the rendering
partial-index DDL uses: `literalSQL()` / `literal_sql`) and bind nothing for
it; InMemory evaluates `p` unchanged. The literal rendering holds integers
and text only, with no `not`, `in` or `like`; anything else is refused with
`invalidQuery`, never compiled another way. A statement carrying a literal
is cached per distinct literal text, so only fixed predicates are wrapped,
never caller-supplied values.
- An `IndexDeclaration` with a `predicate` is a partial index: the SQL
  backends create it as `CREATE INDEX ... WHERE <predicate>`, the predicate
  written with literal values in one spelling both dialects accept and both
  ports render byte-identically (it is part of the layout signature). A
  predicate an index cannot hold is refused, never dropped. InMemory creates
  no partial index: it indexes a partial index's columns over every row, not
  only the rows the predicate selects, and the full query predicate still runs
  on each candidate row.
- An `IndexDeclaration` may carry a `collation`, from the closed set
  `IndexCollation` (one case, `byteOrder` / `ByteOrder`); no free text
  reaches DDL. No collation is the default.
  - PostgreSQL: with `byteOrder`, each key column the declared table types
    Text (regular or generated) is created `COLLATE "C"`, for example
    `CREATE INDEX IF NOT EXISTS "idx" ON "items" ("label" COLLATE "C", "number")`.
    Other key columns are unchanged; PostgreSQL refuses COLLATE on
    non-collatable types (the same scope as B-4). An index with no Text key
    column, or on a table the schema does not declare, gets DDL identical to
    the uncollated index. A partial index's WHERE is not collated.
  - Such an index can serve B-4's `COLLATE "C"` range predicates and ORDER BY,
    which a default-collation index does not.
  - SQLite: the DDL is unchanged, since BINARY is byte order already.
    InMemory ignores the collation.
  - Layout signature: a collated index line gains ` collation=byteOrder`
    after `unique=N` and before any ` where=`. An index with no collation
    renders exactly as before, so existing estates and the cross-port fixture
    are unchanged. A collated index with no Text key column still carries the
    token.
- A kit declares a partial index from the same `StoragePredicate` value its
  query is built from, so the query's WHERE carries the index's terms.
  SQLite answers a bound query from the partial index but re-checks each
  bound term against the table row; a query that must read the index alone
  (a count whose index key does not carry every predicate column) wraps the
  index's predicate in `literal`.
- An index added to a declaration takes a ladder hop in the declaring kit.
  Writer opens create declared indices `IF NOT EXISTS` after the ladder.
- Adding a collation to an index whose name already exists
  on a PostgreSQL estate does not change that index. To collate an existing
  index, give it a new name or ship a `dropIndex` + `addIndex` migration hop.

**B-26 (bounded inventory snapshot):** `captureInventorySnapshot(limits:)`
/ `capture_inventory_snapshot(limits)` captures one immutable copy of the
LocusKit `drawers` and `nodes` tables (`InventorySnapshot.drawersTable` /
`nodesTable`; Rust `INVENTORY_SNAPSHOT_DRAWERS_TABLE` /
`INVENTORY_SNAPSHOT_NODES_TABLE`) from one backend read snapshot, so the two
tables agree. It is a strict storage primitive: callers decode, authorize,
filter and order after capture.
- Limits: `InventorySnapshotLimits(maxRowsPerTable:maxSerializedBytes:)` /
  `InventorySnapshotLimits::new`, at most the production ceiling
  `.production` / `PRODUCTION` (250,000 rows per table, 128 MiB of
  serialized row bytes). Swift's parameterless `captureInventorySnapshot()`
  uses `.production`; Rust's `Default` is `PRODUCTION`. A limit above the
  ceiling is a precondition failure in Swift and
  `InventorySnapshotError::LimitExceedsProduction` in Rust.
- Over a limit, the capture fails with no partial result:
  `InventorySnapshotError.rowLimitExceeded(table:limit:)` /
  `RowLimitExceeded`, or `byteLimitExceeded(limit:)` / `ByteLimitExceeded`.
  The byte count is the length of the canonical row encoding
  (`DatabaseInventory`), counted without building it and reserved before a
  row is kept. Rust wraps a storage failure as
  `InventorySnapshotError::Storage`; Swift throws the `StorageError` itself.
- Backends: SQLite, PostgreSQL and InMemory implement it in both ports. On
  Swift SQLite the capture waits for any open transaction (it takes the
  transaction gate, B-23), reads both tables inside one read transaction,
  and from inside the caller's own block fails at once with
  `transactionConflict`; a table with no registered declaration raises
  `invalidQuery` there (Swift InMemory: a missing table raises
  `invalidQuery`). On SQLite values decode through the row reader and a
  Mode 2 estate's protected columns are decrypted; PostgreSQL decoding
  follows I-3a.
- The protocol default throws `featureGated("inventorySnapshot")`, so a
  third-party conformer opts in explicitly.

**Storage layout upgrade (I-7, B-10).** The storage layout upgrade brings the
storage layout current without a prior schema open. It is a function of the
schema-migrations target that takes the `SchemaUpgradeAdmission` (I-7), over the
`Storage` interface as the admitted schema entry is: Swift
`upgradeStorageLayout(of: any Storage, admission:)` and Rust
`upgrade_storage_layout(storage: &dyn Storage, admission)` (ADR 0291). It checks
the admission first, then runs the layout steps of the backend behind the storage,
reached as the admitted schema entry reaches it. A storage that wraps another
forwards to its base. A conformer that provides no backend gets the admitted schema
entry's typed refusal, and InMemory, which has no layout steps, answers an empty
archive list and writes nothing. There is no per-backend public overload. It is the one
public entry for every PostgreSQL layout step
(ADR 0210): the audit-layout ladder and the estate-ID schema archive have no
public entry of their own. `mootx01 upgrade` (or a kit's public upgrade routine)
must call it once per store before any `migrate`. It is idempotent and may be
called more than once in one upgrade. The admission comes first; without it the
call changes nothing. A non-PersistenceKit store gets the I-7 store refusal
without a write or stamp. A second call on an unchanged, current store writes
nothing. On SQLite it runs the SQLite audit steps of B-10, gated on the layout
version. On PostgreSQL it runs, in this order: the audit-layout ladder (B-10),
the estate-ID schema archive (I-9a), then creates or replaces the zero-argument
`_storagekit_reject_mutation` function only if it is absent from `moot` or its
body differs, then stamps the layout, except on a store the archive left with an
empty estate schema, which it leaves new (I-7). It returns what the archive
moved, in the order the archive moved it (empty on SQLite, and when nothing
moved), so the caller can report it; a failure in any part fails the call with
that part's error, typed, and leaves the parts after it unrun. On InMemory it
returns `fromVersion` = `toVersion` = the storage layout version
(`StorageLayoutLedger.version` / `STORAGE_LAYOUT_VERSION`) with an empty archive
list, and writes nothing.

On SQLite, the guarantee that `openExisting` changes no byte of the database
file requires an admitted storage (`admit` without activation) or a frozen-activated
storage (`admit`, then `activateFrozen()`). Both preserve the journal mode (B-35).
The ordinary constructor sets WAL at connection setup, so an open that
may refuse on the layout stamp admits first.

**B-27 (read-only schema registration):** `openExisting(schema:)` (Swift)
and `open_existing(schema)` (Rust) register a kit's declarations on an estate
that already carries them, without a persistent write. Every backend
implements it in both ports. `openExisting` never stamps. After declaration
validation, SQLite and PostgreSQL first read the layout version. Below 1 they
refuse without writing: `storageLayoutRequiresMigration(storedVersion: <n>, currentVersion: 1)`
with the message in I-7.
On every backend the kit's stored version must then equal the declared version:
a lower one is refused with the frozen-schema refusal,
`frozenSchemaRequiresMigration(kitID:storedVersion:declaredVersion:)` /
`FrozenSchemaRequiresMigration { kit_id, stored_version, declared_version }` (I-7),
and a higher one with `schemaMismatch(expected: <declared>, actual: <stored>)` /
`SchemaMismatch { expected, actual }`, as every other open refuses it (I-7, ADR 0215, ADR 0219).
The ledger is read explicitly, the same way in both ports. A ledger table that does
not exist (SQLite `_storagekit_migrations`, PostgreSQL `_storagekit_meta`, an
estate no kit has opened) and a kit with no ledger entry both read as version 0,
and the call does not create the table. Any other ledger read error, such as a
failed statement, is thrown and is never read as 0. This is the reading
`currentSchemaVersion(for:)` gives; the ledger itself is defined in B-33. Every
declared table must exist, and every declared column must exist at the
backend's native type (else `constraintViolation` "frozen schema is
incomplete"). A SQLite `json` column may be stored as TEXT or BLOB; a
PostgreSQL `json` column is `jsonb`. PostgreSQL compares the spelling the
catalog's `format_type` returns for the type its DDL emits, not the DDL's own
spelling, so every `ColumnType` that `open` creates is accepted: `uuid` is
`uuid`; `bitmap`, `int` and `hlc` are `bigint`; `text` is `text`; `timestamp`
(DDL `TIMESTAMPTZ`) is `timestamp with time zone`; `float` is `double
precision`; `bool` is `boolean`; `blob` and `fingerprint` are `bytea`; `json` is
`jsonb`. Extra physical columns and undeclared tables are accepted. A refusal
changes nothing. On success the declarations join the registry the readers use,
under the backend's registration rule (I-7, "Declarations the readers use").
Nothing on disk changes: the call issues no DDL and writes no ledger, meta or
audit row. It records no undo entry of its own, so rolling back a transaction
that was open when it registered does not remove the registration, whatever the
layout (B-2a, "Schema and dataset DDL"). PostgreSQL's pool creates the fixed
estate schema `moot` on its first connection, for every operation including
this one and `tableExists` (I-9a); that is the pool's behaviour, and neither
call issues DDL of its own. InMemory validates only, since it keeps its
declarations in its table map. On SQLite and PostgreSQL the present-read cache
is evicted on success and on failure, as `open` evicts it (B-13, B-14). The
call only reads, so it is not a gated write (B-2a): on SQLite, in both ports, it
does not wait for another task's or thread's open transaction. The protocol
default throws `featureGated("readOnlySchemaRegistration")` for a conformer that
does not implement it.

**Offline-upgrade attach.** Swift `openExistingForUpgrade(schema: SchemaDeclaration) async throws`
and Rust `open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()>`
run `openExisting` without reading or requiring the storage layout. SQLite and
PostgreSQL validate identifiers and the kit ID, compare the stored kit version
with `schema.version` (an absent ledger or unknown kit reads 0), check the
declared tables and columns, then register the declarations. The identifier,
frozen-schema and incomplete-table refusals still apply. InMemory performs the
same validation as `openExisting`. The attach writes and stamps nothing; the
SQLite byte guarantee above applies. A `Storage` wrapper must forward the call
to its base unchanged. The default answers `featureGated("openExistingForUpgrade")`
(Rust `FeatureGated { feature: "openExistingForUpgrade" }`). Python exposes no attach.

The registration rule differs in one case, a table another kit has already
registered with a different layout. Swift SQLite refuses the new declaration
with `constraintViolation` "table <t> has conflicting declarations from <owner>
and <kit>". Rust SQLite keeps the first registration. PostgreSQL, in both
ports, takes the newer declaration.

**B-28 (retention and erasure primitives):** PersistenceKit ships the
storage half of snapshots and erasure as plain tables and operations over a
`RowStore`; upper kits supply the meaning.
- Snapshot registry (both ports): `snapshot_registry` (`snapshot_id`,
  `hlc`, `physical_time`, `logical_count`, `node_id`, `label`,
  `created_at`) and `snapshot_attestations` (`snapshot_id`,
  `subject_kind`, `subject_id`, `merkle_root`, `key_version`: per-subject
  Merkle roots; the upper kit gives the subject kinds their meaning),
  declared by `SnapshotSchema` / `registry_table_declaration`
  and `attestations_table_declaration`. `SnapshotRegistryOps` /
  `create_snapshot`, `list_snapshots`, `delete_snapshot`,
  and the attestation read. `SnapshotId` is text, minted from a UUID.
  - The snapshot HLC is held at full precision in `physical_time`,
    `logical_count` and `node_id` (`int`, not null, default 0), as the audit
    table holds its HLC (B-10). `create_snapshot` writes all three, and every
    read builds the snapshot HLC from them, so a read returns the HLC that was
    registered on every backend. `hlc` is still written. On SQLite and
    PostgreSQL it holds `HLC.packed`, which keeps only the low 40 bits of
    physical time, 16 of the logical count and 8 of the node id, so it is
    never an ordering key and is never read back as the snapshot HLC.
  - `list_snapshots` returns the snapshots in HLC order: ascending by
    `physical_time`, `logical_count` and `node_id`, then by `snapshot_id`, so
    both ports give one order when two snapshots share an HLC.
  - A row whose HLC does not decode (one of the three columns holds a value
    that is not an integer, or `logical_count` or `node_id` is outside a
    signed 32-bit integer; an absent or NULL column reads 0) makes
    `list_snapshots` throw `corruptStoredValue` / `CorruptStoredValue`
    naming `snapshot_registry` and the first failing column. Every other
    column must decode too: a `snapshot_id` that does not decode, or a
    `created_at` that is not the declared timestamp (NULL or absent included),
    throws the same error naming that column. A `label` that is not text
    reads as no label. The list is never returned with that row skipped: a
    skipped row could hold the lowest HLC and unpin rows the GC must keep.
  - `created_at` is a timestamp column. Both ports write the instant as epoch
    milliseconds (Swift from the `Date`, Rust from the caller's epoch seconds
    times 1000), so every backend stores the same instant, and
    `list_snapshots` reads it back only from a timestamp. Rust returns whole
    epoch seconds, rounded toward negative infinity.
  - A kit that declares the registry adds the three columns to an existing
    table with a ladder hop (I-7b). No backfill runs: a row written before the
    hop reads 0 in each column (I-7b (a)), so it is the first snapshot in HLC
    order and the GC pin keeps every row until that snapshot is deleted.
- GC pin (both ports): `GCPin.minimumRetainableHlc` /
  `gc_pin::minimum_retainable_hlc` is the HLC of the first snapshot in
  `list_snapshots` order, nil when no snapshot exists; `isPinned` /
  `is_pinned` is true for a row HLC at or after it in HLC order, the HLC
  type's own comparison, never the packed integer. Both read the whole
  registry through `list_snapshots`, so a row that does not decode makes
  them throw that `corruptStoredValue` rather than answer. A maintenance
  vacuum must not remove a pinned row.
- Erasure ledger (Swift): `erasure_ledger` (`drawer_id` TEXT primary key,
  `erased_hlc`), append-only (`ErasureLedgerSchema`, B-8). It records that a
  drawer was erased, never the content. `ErasureLedgerOps.recordErasure`
  inserts the drawer_id text as given, once per text (`duplicateKey` on a
  second record of the same text). `isErased` and `lookupErasure` match a
  `drawer_id` stored in any of the given text's spellings (D-5): the text as
  given or, for UUID text, its uppercase or lowercase form; `lookupErasure`
  prefers them in that order. `ErasureLedgerEntry` is the decoded row.
- Erasure overlay (Swift): `ErasureOverlay.apply(rows:config:rowStore:)`
  post-processes query results. `ErasureOverlayConfig` supplies
  `extractErasureId` (nil passes the row through) and `contentColumns`. A row
  whose id is in the ledger keeps its skeleton and has its content columns
  set to null; a row whose ledger check throws is dropped (fail-closed).

**B-29 (SQLite shard write and merge):** parallel bulk-import
workers write into private shard files and one writer merges them.
`SQLiteShard(url:configuration:)` creates the shard exclusively (it throws
when a file already exists at `url`, never reuses or replaces one) and keys
it with the estate's own full-database key, so the key never leaves the
kit. `exec` runs the shard's DDL; `insert(table:columns:rows:)` writes all
rows in one transaction through one prepared statement, after validating
the table and column identifiers (I-21); `close` and
`SQLiteShard.removeFile(at:)` (the file and its WAL and SHM sidecars) end
it. `SQLiteStorage.mergeShard(url:copySQL:)` attaches the shard under the
estate's key (`KEY ''` for a plaintext estate; a key not in the raw-key form is
refused with `invalidConfiguration`, never attached as `KEY ''`, B-12 "The key
form"), runs the cipher check on `shard` after a keyed attach (a refused check detaches the shard and throws; B-12, "The cipher check"), runs the caller's copy
statements (which name the shard as `shard.<table>`) in one transaction,
commits and detaches. It is a gated write (B-2a): it waits for another
task's open transaction. Inside the caller's own transaction it is refused
with `backendError` before the connection is touched: SQLite accepts an
ATTACH there, but the merge's own BEGIN IMMEDIATE cannot nest and the shard
could not be detached until the outer transaction ends, so it would stay
attached and fail every later merge. Rust `Storage::merge_shard(shard_path,
copy_sql)` is its twin with the same bracket, key source, gate and refusal
(`BackendError`); only `SqliteStorage` overrides it, every other backend
returns `FeatureGated { feature: "mergeShard" }`, and a `Storage` wrapping a
SQLite estate for a consumer that merges shards must forward it. A failed
copy statement rolls the whole merge back, and the shard is detached on
every path. The copy statements run as raw SQL, so the merge delivers no row
change notifications in either port. Its tables cannot be known from the
raw SQL, so it emits no TableChange and other observers are not notified.
The storage's own row-store cache is evicted instead: on every path, success
and failure, the merge evicts every present entry, as a transaction end does
(B-13, B-14). Schema evolution uses the same evict-all rule (B-14). Both ports.
The shard writer is in both ports:
Swift `SQLiteShard(url:configuration:)` and Rust
`SqliteShard::create(path, &configuration)`, each keyed with the estate
configuration's whole-file key, the key the merge attaches under, so a shard
always decrypts in the merge. Each writer runs the cipher check on `main` right after keying, and a refused check refuses the create (B-12, "The cipher check"). Pass the open estate storage's configuration,
which carries an explicit FullDatabase key or the install `db.key` it
adopted at open, or the plaintext configuration of an estate opened with its
encryption pending (B-12, "The file decides"). Both create the file exclusively (an existing file is
refused, never reused or replaced), insert in one transaction through one
prepared statement after validating the table and column names (I-21), and
remove a merged shard with its WAL and SHM sidecars (`removeFile(at:)` /
`remove_file`). Both writers and both merges run the R-93 guard on the shard
path before they touch it: an absent or zero-length path beside its
`<shard>.pre-encryption` aside is refused with the guard's text, and nothing is
written (the open-path rules above). A consuming kit writes shards through this writer, not a
key of its own choosing: a sibling `db.key` matches only an estate that
adopted it, not one opened with an explicit key. A consuming kit merges
through `merge_shard`, never through a second connection of its own on the
estate file: that connection is invisible to the gate and its transaction
can hold the write lock past the estate connection's busy timeout.

**B-30 (LIKE matching, one rule on every backend):**
`StoragePredicate.like(column, pattern, escape:)` /
`StoragePredicate::LikePattern(column, pattern, escape)` selects the same rows on
InMemory, SQLite and PostgreSQL, in both ports. The rule is SQLite's
built-in LIKE:
- `%` matches any run of zero or more characters and `_` exactly one, a
  character being one Unicode scalar (Swift `Unicode.Scalar`, Rust `char`,
  one UTF-8 character to SQLite); both match a newline.
- Case: ASCII `A`-`Z` and `a`-`z` compare equal; every other character
  compares exactly, so `É` does not match `é` (no Unicode case folding).
- The match covers the whole value. A NULL or absent column is UNKNOWN and
  never matches, nor does its `not` (I-5).
- The rule is for text columns. On a column of another type the backends
  differ: SQLite matches the value's text form, InMemory never matches, and
  PostgreSQL refuses the statement.
- With an escape character, the character after it is literal. The escape
  is read before the wildcards, so an escape of `%` or `_` stops that
  character being a wildcard; a pattern ending in a lone escape matches no
  row. Without one, no character escapes, backslash included.
- SQLite runs its own LIKE (`LIKE ? ESCAPE ?` when an escape is set).
  PostgreSQL's LIKE compares case-sensitively and escapes with backslash by
  default, so the PostgreSQL compilers fold the column with
  `translate(column, 'A..Z', 'a..z')` and bind the pattern rewritten under
  this rule (literals folded, a literal `%`, `_` or `\` behind a backslash)
  with `ESCAPE '\'`; a lone trailing escape compiles to `FALSE`. The fold
  keeps a btree index on the column from serving the LIKE. InMemory
  evaluates the rule directly, row store and dataset store alike.
- To match a caller-supplied literal, escape it with
  `StoragePredicate.escapeLikeLiteral(_:escape:)` / `escape_like_literal`,
  which puts the escape before every `%`, `_` and escape character.

**B-31 (an unresolved name is refused, never read as a literal, K-535, S-44):**
a read that names a declared column the physical table lacks fails on every
backend. On SQLite the double-quoted-string fallback is off (B-12, "The SQLite
open setting"), so an unresolved `"name"` is never read as a string literal and
is never returned as the column's value. Such a read fails with `no such
column`, surfaced as `StorageError.backendError(underlying:)` (Swift) or
`StorageError::BackendError { underlying }` (Rust). PostgreSQL's equivalent
refusal (SQLSTATE 42703, undefined column) is also `backendError` in both ports,
so the backends agree (I-1, C-1). The same holds for an unresolved name in DDL,
such as an index column or a `CHECK` expression: the statement fails, and the
name is never stored as a literal.

**B-32 (table existence):** `tableExists(_:)` (Swift) and `table_exists(name)`
(Rust) report whether a base table of that name is present in the backend's
catalog. The answer depends on the catalog, not on the declarations: a declared
table that is physically absent answers false, and a physically present table
that no declaration names answers true. Checks run in this order, before any
SQL or state access, and a refusal is never reported as false:
1. the name is validated as a plain identifier; an invalid name throws
   `invalidIdentifier`;
2. a name that starts with `_storagekit_` throws `invalidQuery` with the detail
   "reserved table name: <name>". The prefix check is ASCII case-insensitive on
   SQLite, which folds ASCII case on lookup, and exact on PostgreSQL and
   InMemory;
3. the catalog lookup, with the name bound as a parameter. Case follows each
   backend's read resolution. SQLite reads `main.sqlite_master` only, so the
   tables of an attached shard and the temp tables are not seen, and it matches
   the name case-insensitively. PostgreSQL resolves the name through the pool's
   search path, as reads do, counts only ordinary and partitioned tables, and
   matches case-sensitively. InMemory matches the exact key of its table map.

A view, an index or a sequence of the name answers false. Any other failure (a
closed connection, a failed catalog statement) throws its error and is never
mapped to false. The call reads no registry, writes nothing and takes no write
gate. It issues no DDL of its own; on PostgreSQL the pool creates the fixed
estate schema `moot` on its first connection, before any operation runs (I-9a),
as it does for every other call. The protocol default throws
`featureGated("tableExists")`.

After another kit drops a declared table and this kit reopens at its current
version, the answer differs by backend. SQLite's `open` creates each absent
declared table, so `tableExists` answers true. InMemory's `open` at the current
version does not recreate it, so the answer is false.

**B-33 (schema ledger presence, S-195):** `schemaLedgerVersion(for:)` (Swift,
returning `SchemaLedgerVersion`) and `schema_ledger_version_for(kit_id)` (Rust,
returning `SchemaLedgerVersion`) report whether the schema-version ledger exists
and, when it does, the version it records for the kit. The answer is the same on
every backend in both ports:
1. `absent` / `Absent` means exactly that the ledger table does not exist:
   - SQLite: no `main.sqlite_master` row of type `table` named
     `_storagekit_migrations` (matched case-insensitively), the probe
     `openExisting` uses;
   - PostgreSQL: no ordinary or partitioned table (`pg_class.relkind` `r` or `p`)
     at `to_regclass` of `_storagekit_meta` through the pool's search path, the
     rule `tableExists` uses, so a view of that name is not a ledger;
   - InMemory, which keeps no table: the ledger exists once an `open` or
     `migrate` on that storage instance has passed validation (the point at which
     the SQL backends run the ledger DDL), and from then on for the life of the
     instance. A never-opened instance answers absent, `openExisting` does not
     create the ledger, and an open refused by its validation (for example an
     invalid table name) leaves it absent. A transaction rollback restores the
     prior state, as SQLite's DDL rolls back.
2. A ledger with no row for the kit answers `version(0)` / `Version(0)`, never
   absent.
3. A ledger row answers `version(n)` / `Version(n)`. A stored value that is not
   an integer throws: on SQLite `backendError` / `BackendError` with the text
   "`_storagekit_migrations.version for kit <kit> is not an integer: stored as
   <TEXT|REAL|BLOB|NULL>`", on PostgreSQL `corruptStoredValue` /
   `CorruptStoredValue`. The width a stored version is read at:
   - Swift SQLite reads a stored INTEGER as `Int` (64-bit), exactly. A Swift
     open accepts any `Int` version and stamps it, so its reader accepts every
     value its writer can store; only a storage class other than INTEGER throws.
   - Rust SQLite reads it as `i32`, the width of every Rust declaration, so
     Rust never stamps a wider one. A stored INTEGER outside `i32` throws
     `BackendError` with the text "`_storagekit_migrations.version for kit <kit>
     is outside the i32 range: <stored>`".
   - PostgreSQL, both ports: a value that does not read as a signed 32-bit
     integer throws `corruptStoredValue` / `CorruptStoredValue`.

   The ports therefore agree on every version a Rust declaration can hold. The
   one width difference: a SQLite ledger whose stored version is outside `i32`
   (only Swift can write one) reads exactly on Swift and is an error on Rust.
   Nothing is truncated or coerced to 0. These widths are the open paths'. The
   recorded-version probe (B-37) has its own reader, which reads a stored
   INTEGER as 64-bit in both ports, so it reports a Swift-written version that
   Rust's open would refuse.
4. Every other failure throws and is never read as absent or 0: a failed probe
   or read, a closed SQLite connection (Swift `backendError`), a closed PostgreSQL pool
   (`backendUnavailable` / `BackendUnavailable`), a ledger table missing its
   `version` column.
5. The call only reads. It issues no DDL, writes no ledger or audit row, takes no
   write gate and changes no registry or cache, so it creates no ledger. On
   PostgreSQL the pool still creates the fixed estate schema `moot` on its first
   connection (I-9a), as it does for every call; the call creates no
   `_storagekit_meta`.

`currentSchemaVersion(for:)` / `current_schema_version_for` reads through the
same path on every backend in both ports: absent reads as 0, `version(n)` as
`n`, and every error of rules 3 and 4 is thrown (I-7, B-27). SQLite's `open`
and `migrate` read the kit's stored version through the same rule 3, so an open
over a ledger row whose version is not an integer (either port), or on Rust is
outside `i32`, throws and leaves the row unchanged; it does not replay the
ladder from 0.

The no-argument `currentSchemaVersion()` / `current_schema_version()` answers
the largest version the ledger holds across every kit. On an absent ledger
SQLite and PostgreSQL throw, and InMemory returns 0. A ledger with no rows
answers 0. On SQLite the read is strict in both ports, as rule 3 is:
- every row is checked, not only the largest, so a row whose stored value is
  not an integer throws `backendError` / `BackendError`, text
  "`_storagekit_migrations.version is not an integer: stored as
  <TEXT|REAL|BLOB|NULL>`", wherever it falls in the order;
- on Rust, a largest stored INTEGER outside `i32` throws `BackendError`, text
  "`_storagekit_migrations.version is outside the i32 range: <stored>`";
- every failure of rule 4 throws.
It never reads a failed or damaged ledger as 0. PostgreSQL reads the global
`schema_version` key, and a value that is not an integer throws
`corruptStoredValue` / `CorruptStoredValue`.

The protocol default throws `featureGated("schemaLedgerVersion")`. A `Storage`
that wraps another must forward the member to the storage it wraps; one that
does not answers `featureGated` for the wrapped backend. The test-support
wrappers forward it in both ports.

**B-34 (no-tables fact, S-243, S-252):** `hasNoTables()` (Swift) and
`has_no_tables()` (Rust) report whether the estate holds no table, independent
of declarations or ledger contents. For I-7 a durable store is new exactly
when this returns `true`: no table in SQLite `main` or PostgreSQL `moot`.
Tables without a ledger still count. The rules are:
1. SQLite counts every row of `main.sqlite_master` whose type is `table`,
   including the internal `_storagekit_migrations` and `_storagekit_audit`
   tables and any table SQLite itself generates. Attached databases, temp
   tables, views, indexes and triggers are not counted.
2. PostgreSQL counts ordinary (`relkind` `r`), partitioned (`p`) and foreign
   (`f`) tables in the estate schema `moot` only. Ordinary partitions count.
   Tables in other schemas do not count, regardless of `search_path`. Views,
   materialized views, sequences and indexes do not count.
3. InMemory counts the schema-version ledger (present once an `open` or
   `migrate` on the instance has passed validation, B-33), each ordinary table
   the instance holds, each dataset table the dataset store holds, and two
   virtual tables, one for blobs and one for audit rows. The virtual tables
   stand for the persisted backends' tables, which a write creates and which
   outlive their rows. The blob table is materialized by the first successful
   blob put, zero-byte values included. The audit table is materialized by the
   first successful append of a non-empty batch. Once materialized, a virtual
   table stays after its last value is removed. Its existence is part of the
   whole-state transaction snapshot, so a rolled-back transaction restores the
   existence it had at entry. Reads, deleting an absent blob, an empty batch and
   a rejected mutation materialize nothing. The ledger's presence does not depend
   on the virtual tables. The Rust InMemory dataset store keeps its tables outside
   every transaction snapshot (the exception B-2a states), and this contract gives
   no rollback guarantee for them.

A failure throws its error and is never read as empty. On SQLite that is a failed
catalog read or a closed connection (`backendError` / `BackendError`). On
PostgreSQL a failed catalog statement is `backendError` / `BackendError`, and a
closed pool is `backendUnavailable` / `BackendUnavailable`. The call reads only: it reads table
state, not a declaration registry, issues no DDL, writes nothing, takes no write gate
and changes no cache.
The pool creates the estate schema `moot` on its first connection (I-9a), as it
does for every call. The probe does not provision a store. B-32's `tableExists`
asks about one name; `hasNoTables` counts all tables in the scope above.

The protocol default throws `featureGated("hasNoTables")`. A `Storage` that wraps
another must forward the member to the storage it wraps, so the answer and any
error come from that storage; one that does not answers `featureGated` for the
wrapped backend. The test-support wrappers forward it in both ports.
The default `databaseHasUserTables` throws `featureGated(feature: "databaseHasUserTables")`
(Rust `FeatureGated { feature: "databaseHasUserTables" }`) and never returns false.
A storage wrapper must forward it to its base rather than inherit the default,
as for `hasNoTables`.

**databaseHasUserTables.** Swift `databaseHasUserTables() async throws -> Bool`;
Rust `Storage::database_has_user_tables(&self) -> StorageResult<bool>`. True when
the database holds any table in any schema, internal tables included: the ledger
and `_storagekit_*` tables count, so an opened estate with no declared table
reads true. Unlike `hasNoTables`, it is not limited to the estate schema.

1. PostgreSQL: true when any relation of kind `r` (ordinary), `p` (partitioned)
   or `f` (foreign) exists in any schema except `pg_catalog`, `information_schema`,
   and the `pg_toast*` and `pg_temp*` schemas. `search_path` plays no part.
   Views, materialized views, sequences, indexes and another session's temporary
   tables do not count. A table outside `moot` makes it true while `hasNoTables`
   is also true if `moot` holds no tables.
2. SQLite: the whole `main` file, the same answer as `!hasNoTables`.
3. InMemory: the whole store, the same answer as `!hasNoTables`.

It provisions nothing and reads no ledger: its SQL only reads, takes no write
turn and changes no registry or cache. PostgreSQL's pool still creates `moot`
on its first connection, as for every operation (I-9a). Catalog and connection
errors propagate and are never reported as false. Refusal gates
(not-a-PersistenceKit-store) stay on `hasNoTables`.

**B-35 (admission open, SQLite only; S-228, S-229):** one call lets a caller
decide what an existing estate file is through the connection it will keep,
refuse the file without writing to it, and activate it for writes. It is a
concrete member of the SQLite backend in both ports, not a `Storage` protocol
member. PostgreSQL and InMemory have no such call, and this contract states
nothing about them. The ordinary constructors (`SQLiteStorage(configuration:)` /
`SqliteStorage::new`) keep their open steps and their order, with three changes:
they use the busy-timeout conversion of `admit` step 4, Swift's also sets
the busy timeout through the C API right after the open, and for an existing
regular file they open the connection before classifying the file through it
(the lock rule, below).
- Admission open: Swift `SQLiteStorage.admit(configuration:)`, Rust
  `SqliteStorage::admit(config)`. It returns `nil` / `None` when nothing is at
  the path; otherwise it returns a storage that reads and does not write, with
  the file state it found (`admittedFileState` / `admitted_file_state()`).
- Activation: `activate()` makes the admitted storage writable.
  `activateFrozen()` / `activate_frozen()` instead enables read-only transactions.
- Exclusive create: not delivered by this version. Its design obligations are
  stated under *Deferred: exclusive create*, after the activation rules below.

No `StorageError` case is added. The outcome a caller branches on is a return
value (`nil` / `None` for absent); every failure uses an existing case.

*What "unchanged" means (S-228 Q1).* A refused open leaves the file unchanged
(R-287 item 4, S-195, S-214): after dropping an admitted storage that was never
activated or one that was frozen-activated, the main file and any pre-existing
`-wal` are byte-identical. Only on a WAL estate without sidecars may an empty
`-wal` and a `-shm` appear. A frozen-activated rollback-journal estate creates
no `-wal`. A hot `-journal` left by a crashed
rollback-mode writer is rolled back into the main file by the first read; that is
SQLite's crash recovery, not a write by the open. The admission open meets this
for a rollback-journal file as well as a WAL file: it is the fix for K-746 (the
ordinary constructor switches a rollback-journal file to WAL, header bytes 18-19,
before any caller check can run). K-746 is closed for every caller that opens
through `admit`; the ordinary constructor keeps that switch, and each consumer
adopts the admission open in its own change.

*`admit`, in order (both ports):*
1. The backend must be SQLite and name a file. Another backend, an empty path,
   the path `":memory:"` and a path whose final component is `:memory:` are
   refused with `invalidConfiguration` / `InvalidConfiguration` in both ports,
   before anything is opened or created: admission is for files. Rust also
   refuses a path that starts with `file:`. Its configuration path is a string
   and it opens with `SQLITE_OPEN_URI`, so SQLite would read such a path as a
   URI (an in-memory database, or a file other than the one the string names)
   while the guards and the `lstat` read it
   as a relative path. Swift has no such refusal and no such case: its
   configuration is a `URL`, whose `path` the guards, the `lstat` and the open
   all use, and it opens without `SQLITE_OPEN_URI` (its SQLCipher build does not
   enable URI filenames), so SQLite reads that path as a file name. The
   ordinary constructors' own refusals are unchanged.
2. The read-only guards, in the ordinary open's order: the key-form check (B-12,
   "The key form"), the symlink refusal (I-29, final path component), the
   zero-length-with-other-links refusal (R-55) and the pre-encryption orphan
   guard (R-93, R-123). Nothing is created.
3. `lstat` the path. When nothing is there (not found, or a parent component
   that is absent or not a directory), the call returns `nil` / `None`, and no
   directory, file, key or sidecar is created. A directory at the path also
   returns `nil` / `None`, as the file-state classifier reads it as absent.
   - *A zero-length main file beside a `-wal` that is not empty is not an
     empty file.* When `lstat` finds a zero-length regular file at the path and
     a `-wal` beside it that is anything other than absent or a zero-length
     regular file with one link, the call throws `backendUnavailable(reason:)` /
     `BackendUnavailable { reason }` before anything is opened and before any
     SQL. The two ports apply one `-wal` rule, read from `lstat` records alone
     (Swift `walHoldsNothingByLstat`, Rust `wal_holds_nothing`): a `-wal` of
     non-zero length, a symbolic link (whatever it reaches), a zero-byte
     regular file with a second hard link, any other file type and any `lstat`
     failure other than not-found all count as not empty. A symbolic link or a
     second hard link reaches a file whose content the `-wal`'s own `lstat`
     record does not show. The reason text is the same in both ports:
     `estate at <path> has a zero-length main file beside a -wal that is not
     empty: the -wal can hold committed transactions the main file lacks, and
     SQLite deletes the -wal of a zero-page database on its first read. The
     admission open does not open it; nothing was changed.` The cause is
     SQLite's own: on a database of zero pages its first read deletes the
     `-wal` (`pagerOpenWalIfPresent`), keyed or not and under `query_only` too,
     so a `-wal` holding committed transactions the main file lacks would be
     lost. Every file-system
     classification of the estate is therefore made by `lstat` before the
     connection's first statement. Both ports check this here and again after
     the open, before the key decision and the first SQL (step 6), on every pass. R-38 and S-229 (an empty file is
     new and is never refused) apply to the Empty identity only: the main file
     a regular file of zero bytes with one link, and its `-wal` absent or a
     zero-length regular file with one link.
4. Open read-write without the create flag through the open entry point (B-12).
   The open creates nothing and runs no SQL. Then, through the C API only, so
   `PRAGMA key` stays the first SQL statement: the double-quoted-string fallback
   off (B-12, "The SQLite open setting"), `SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE` = 1,
   and the configuration's busy timeout (`busyTimeout` / `busy_timeout_secs`).
   Both ports convert the seconds to whole milliseconds without a trapping
   conversion: zero, negative and NaN give no wait, and values at or above
   `Int32.max` / `i32::MAX` milliseconds, +infinity included, give that maximum;
   a value in range is truncated to whole milliseconds. Every open of both
   ports uses this one conversion (Swift `SQLiteConnection.busyTimeoutMilliseconds`,
   Rust `busy_timeout_of`). The ordinary opens set it through the C API before
   `journal_mode = WAL`, so that statement waits on a lock another connection
   holds: Swift right after the open, before the key, and again in its
   `PRAGMA busy_timeout`; Rust after the key. The admission open sets it
   through the C API.
   A value out of range is clamped as above and never stops the open. The
   timeout bounds each SQLite lock wait, not the whole call (*Waiters*, below).
   - A file that vanished since step 3 returns `nil` / `None`. Swift detects it
     from the failed open itself (`SQLITE_CANTOPEN` with system errno `ENOENT`);
     Rust re-runs `lstat` after a failed open and treats not-found, or a parent
     component that is not a directory, as nothing there.
   - Any other failed open throws `backendError` / `BackendError` whose text
     starts `sqlite open: `. An existing file SQLite cannot open (for example a
     file of mode 000) is refused this way in both ports.
5. Classify the file for the key decision, through the connection's own file
   handle: the `lstat` records of the path and its `-wal`, and the main file's
   length and first 16 bytes read through the VFS file the connection opened
   (`SQLITE_FCNTL_FILE_POINTER`, then its `xFileSize` and `xRead`). No second
   descriptor is opened on the main file (the lock rule, below). The classes are
   those of EstateEncryption's `detectEstateFileState` /
   `detect_estate_file_state`, by the same rules but one:
   - Nothing at the path, or a directory, is absent: the connection is closed and
     the call returns `nil` / `None`. Any other `lstat` failure, and anything
     but a regular file, is ciphertext.
   - A zero-length file is empty when it has one link and its `-wal` is absent
     or a zero-length regular file with one link; otherwise it is ciphertext.
     Step 3 has already refused one beside a `-wal` that is not empty, by the
     same `-wal` rule, and R-55 one with other links, so ciphertext here comes
     only from a file that changed since. A
     `-journal` beside it does not change that: SQLite never treats a journal
     beside a zero-length file as hot. Reading such a file as ciphertext would
     make an admission without a key refuse for want of one.
   - Sixteen or more bytes are plaintext when they start with the 16-byte magic
     `SQLite format 3\0`; anything else (1 to 15 bytes, no magic, a failed read)
     is ciphertext.

   This classification takes no lock; step 8 reports the state found under the
   lock.
6. Repeat the zero-length-main-beside-WAL check before the key decision in both
   ports. The key decision is load-only (B-12, the admission row of "The file decides").
   A plaintext file opens without a key, pending encryption when a key is
   configured. Swift keys an empty or ciphertext file with the configured key
   only; a ciphertext regular file with no configured key and no row encryption
   is refused with `backendUnavailable`. Rust uses the configured key or, for the
   install key, `read_install_key(directory)`. Nothing is written beside the
   file.
7. When keyed, `PRAGMA key` and the cipher check (B-12, "The cipher check"). Then
   `PRAGMA query_only = 1` on the connection. The write refusal of an admitted
   storage is the explicit phase check stated below, not `query_only`.
8. Classify under a shared lock, inside one read transaction on the admission's
   own connection: `BEGIN`, a read of `sqlite_schema` (which takes the shared
   lock, a WAL read lock on a WAL file, and decodes page 1 through the key when
   keyed), `PRAGMA page_count`, `PRAGMA journal_mode`, then `COMMIT`. `BEGIN` and
   `COMMIT` write nothing under `query_only`. Both ports read the journal format
   from the connection: `journal_mode` reports `wal` exactly when header bytes
   18-19 select WAL, since SQLite opens such a file in WAL mode on its first
   read. A successful unkeyed read means the plaintext magic was present (SQLite
   refuses a file without it); a successful keyed read with pages is a
   ciphertext file.

   | State (Swift / Rust) | Test |
   |---|---|
   | `empty` / `Empty` | page count 0 |
   | `plaintext(journal:)` / `Plaintext { journal }` | an unkeyed read with pages; the journal format is `wal` / `Wal` when `journal_mode` reports `wal` (header bytes 18-19 are 2), `rollback` / `Rollback` otherwise |
   | `ciphertext` / `Ciphertext` | a keyed read with pages: page 1 read through the key of step 6 |

   When the state under the lock disagrees with the state of step 5 (for example
   empty at step 5, ciphertext now), or a read under the lock fails and the
   file's state through the connection has changed since step 5, the connection
   is closed with no checkpoint and admission restarts once from step 2. A second
   disagreement throws `backendError` / `BackendError` with the text `estate at
   <path> changed during admission`.
9. Not run: `journal_mode=WAL`, `synchronous`, `wal_autocheckpoint`,
   `journal_size_limit`, `foreign_keys`, `mmap_size`, `cache_size`,
   `temp_store`, `chmod` and Data Protection. No DDL runs and no ledger is
   created.
10. The storage is returned with its file state.

*The admitted storage.* Every read works: row, blob and audit reads, counts,
`openExisting(schema:)`, `openExistingForUpgrade(schema:)`, `schemaLedgerVersion(for:)`
(B-33), `tableExists` (B-32) and stats. While still admitted, both ports refuse:
- row, blob, audit and dataset writes, including no-op writes such as empty
  dataset appends and audit batches and idempotent dataset DDL;
- transactions, before their callback runs;
- schema DDL: `open(schema:)` / `open`, `migrate`, and the schema maintenance
  calls `renameSchemaKit` / `rename_schema_kit` and `repairAuditChronology` /
  `repair_audit_chronology`;
- `mergeShard` / `merge_shard`;
- both checkpoint brackets of B-24: `withBulkWrites`, `withBulkWrites(options:_:)`
  and `withDeferredCheckpoints` / `with_bulk_writes`, `with_bulk_writes_options`
  and `with_deferred_checkpoints`;
- the on-demand checkpoint of B-24: `checkpointWAL(mode:)` / `checkpoint_wal`;
- the index-drop window of B-36: `withIndicesDropped` / `with_indices_dropped`;
- physical maintenance (§ 11): `performMaintenance` / `perform_maintenance`;
- Swift `normalizeGeometry()` (Rust has no geometry swap; INTERFACE § 12).

Both ports explicitly check the open phase before any write, including no-op
writes and transactions; a refused transaction never runs its callback. Swift
throws `backendError` with the text `admitted storage is not activated; call
activate() before <operation>`. Rust returns `BackendError` with the text
`<step>: admitted storage is not activated; call activate()`; for
`perform_maintenance` it is `MaintenanceError::BackendFailure { reason }`.
After that refusal, the same check retries a pending synchronous restore
(B-24) and refuses with `backendError` / `BackendError` when the retry fails;
Rust `perform_maintenance` gives `MaintenanceError::BackendFailure`.
`query_only` remains a connection setting, not the write refusal mechanism. The
close of an admitted storage that was never activated does not checkpoint, so
the file is unchanged in the sense above.

`admittedFileState` / `admitted_file_state()` reports the state found at
admission, and keeps reporting it after either activation. It is `nil` / `None` on a
storage from the ordinary constructor.

*`activate()`.* A connection that is read-only at the OS level is refused first
(below). Then `query_only` = 0, `SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE` = 0, then the
deferred steps in the order the port's ordinary constructor runs them.
- Swift: Data Protection, `chmod 0600` on the main file, `-wal` and `-shm`,
  `journal_mode=WAL`, `synchronous`, `wal_autocheckpoint`,
  `journal_size_limit`, the busy timeout, `foreign_keys`, `mmap_size`, the
  length limit, then `cache_size` and `temp_store` when set.
- Rust: `journal_mode=WAL`, `synchronous`, `journal_size_limit`,
  `foreign_keys`, `mmap_size`, then `cache_size` and `temp_store` when set.
  The Rust ordinary open chmods only a file it created, so `activate` chmods
  nothing; this is the existing port divergence of the ordinary open, kept.

A connection that is read-only at the OS level (`sqlite3_db_readonly` is 1, for
example a file of mode 0444) makes `activate` throw `backendError` /
`BackendError` before anything changes. When a later step fails, `query_only` and
no-checkpoint-on-close are set again and the storage stays admitted; steps that
already ran (the WAL switch, for one) are not undone. Swift also refuses
`activate()` inside a transaction block with `backendError`. `activate` is
idempotent and does nothing on an ordinary storage. After it, the storage
behaves exactly as one from the ordinary constructor.

*`activateFrozen()` / `activate_frozen()`.* On an admitted storage, both ports
keep `query_only` and no-checkpoint-on-close set. They apply `synchronous`,
`journal_size_limit`, `foreign_keys`, `mmap_size` and the configured `cache_size`
and `temp_store`. Swift also sets `wal_autocheckpoint`, `busy_timeout` and the
length limit. Rust keeps the busy timeout set at admission. Neither port switches
journal mode, runs `chmod`, applies Data Protection or refuses an OS-level
read-only connection: a frozen open writes nothing (ARIA_MCP_SERVER_SPEC S-11).
A rollback-journal estate stays in rollback mode without creating a `-wal`;
a WAL estate keeps its main file and `-wal` bytes (S-228 Q1 above).

The storage is now frozen-activated. Reads, read snapshots and read-only
transactions run; `transaction` begins with `BEGIN DEFERRED`. Writes, write
brackets and setup changes fail with `backendError` / `BackendError` containing
`frozen storage refuses writes` (Rust physical maintenance reports
`MaintenanceError::BackendFailure`). `activate()` is refused. Frozen activation
is a no-op if already frozen-activated and is refused on an ordinary or
writable-activated storage.

*Deferred: exclusive create (not delivered by this version).* A create of a new
estate with exactly one winner when two first runs race is not part of this
version, and no public member carries it. Its design obligations stay open and
are tracked as open work, not as delivered behaviour; the admission open does
not stand in for them. The obligations are:
- On an absent path, the new estate is built at a private aside name and
  published by a no-replace link that does not follow a symbolic link (an
  `O_CREAT | O_EXCL | O_NOFOLLOW` aside, a `linkat` with no flags), so a reader
  at the estate path sees nothing until a complete, checkpointed estate appears.
  The identity of the aside file the building connection has open is checked
  before the initializer runs and again before publication. A failure before
  the link removes the aside and its sidecars; nothing is published.
- On an existing empty file (R-38: new, never refused), the estate is
  initialized in place under an exclusive lock held from the empty re-check
  through the first schema commit. The same file identity is checked under the
  lock before the initializer runs. The initializer's journal mode, the
  refusal of activation and maintenance inside the initializer, and the absence
  of a leftover `-journal` are specified with the create, not here.
- A reclassification of the path when it changes under a wait is bounded, the
  exclusive key decision and the recovery and rollback semantics of a failed
  initializer are specified with the create, and no waiter outcome is promised
  for an ordinary constructor racing an in-place create.
- The create is governed by S-228, S-229 and S-257. Until it is delivered, a
  first run uses the ordinary constructor, and concurrent first runs have no
  promised outcome. The estate path itself must be guarded against symbolic
  links, not only the aside. R-78 key exclusivity applies.
- OPEN gates for both ports: two absent-path initializers build asides before
  either returns; exactly one creates and the other reports already existing,
  whose admission sees the winner's marker and ledger, with no aside left.
  For an existing empty file, the second creator waits for the first, then
  reports already existing; admission sees the marker and ledger, no journal
  remains and header bytes 18-19 are `02 02`.
- OPEN: compare path and open-file identity before the initializer, including
  the Rust aside, and before publication. Reclassify a changed path a bounded
  number of times and return `backendError` / `BackendError` on repeated change.
  A zero-length main beside a committed WAL, or an empty WAL that is a symlink
  or has another hard link, must not be initialized; report already existing
  without running the initializer and leave main, WAL and sidecars unchanged.
- OPEN cross-process lock gates: another process cannot read schema or begin an
  immediate transaction while the in-place initializer holds the lock, and the
  file remains empty; after release creation completes, without the other
  process's table, with WAL header bytes. Admission in the same process must
  not release that lock; a waiting admission sees the created estate.
- OPEN initializer and publication gates: in-place activation, maintenance and
  Swift geometry normalization are refused inside the initializer, while writes
  and open work; afterward the ordinary storage writes with WAL header and no
  journal. Aside activation and maintenance work as ordinary storage, whose
  admitted state is absent; Rust also checks encryption is not pending, the
  estate path, marker and writes. Both initializers enforce foreign keys.
  Swapping the aside for a symlink or different inode fails without publication,
  removes the aside and preserves the swap target's bytes and regular-file/link
  properties; error text says nothing was published. An aside reader holding WAL
  or an initializer retaining the storage likewise fails without publication or
  leftover aside. A release before PERSIST leaves no journal, leaves the file
  empty and permits another connection to lock it.
- OPEN configuration gates: non-SQLite backends and paths naming no estate file
  are invalid configuration, with no initializer or files created. OPEN waiter
  gates: a differently keyed in-place waiter waits and reports already existing,
  not an error; admission with the appropriate key sees the winner's state and
  marker. A waiter timing out after the holder writes reports already existing;
  one timing out while still empty returns the SQLite busy backend error. The
  holder subsequently creates the estate with its marker. The first waiter
  uses a 1 s timeout and returns after at least 0.9 s; the second uses 0.3 s
  and returns after at least 0.25 s with the file still empty. OPEN busy-timeout
  bounds apply to aside and in-place initializers and returned storage in both
  ports. The lock gates use a second-process `sqlite3` shell: Swift uses
  `/usr/bin/sqlite3` and records a skip if absent; Rust uses that path or the
  first on `PATH`, fails if absent when `SQLITE_CLI_TEST_REQUIRED` is `1`, and
  otherwise prints a not-exercised skip.

*Waiters.* A waiter is any open through `admit`. It sets the busy timeout before
its first read, so it waits on a lock another connection holds, up to the busy
timeout for each SQLite lock wait. An `admit` whose key decision no longer fits
the file it found restarts once (step 8) and then decides as a fresh admission
of that file would. The busy timeout bounds each SQLite lock wait, not the call:
`admit` can wait again after its restart, so one call can wait longer than one
busy timeout in total. When a wait runs out, `admit` throws `backendError` /
`BackendError` unless the file's state changed meanwhile, in which case it
restarts as step 8 states.

*The lock rule (both ports).* Under a held lock, the admission open never opens
a second descriptor on the estate file. SQLite's unix VFS locks with POSIX
`fcntl` locks, and closing any descriptor on a file releases every such lock
the process holds on it, another connection's included, so another process
could then take the lock. The admission open inspects the estate file only
through `lstat` records and through the file handle of the connection it
opened: the guards of step 2 and the `lstat` of step 3 open nothing, and the
classification of step 5 reads through the connection's own VFS file.

*The other open paths and the lock rule (both ports).* No PersistenceKit open
path opens a descriptor of its own on an estate file. Closing a SQLite
connection releases only that connection's locks, never another connection's:
the unix VFS keeps the descriptor open while any other connection in the
process holds a lock on that file. So Swift
`SQLiteStorage(configuration:)`, Rust `SqliteStorage::new`, and the Rust
raw-connection helpers `apply_install_encryption_to_conn_with_backup` and
`attach_with_install_key` classify the file only through `lstat` records and
the length and first 16 bytes read through a SQLite connection's own VFS file
(`SQLITE_FCNTL_FILE_POINTER`, then its `xFileSize` and `xRead`):
- For a regular file, the ordinary constructors open their connection first,
  with the flags their own open uses (create included) and with no SQL and no
  key, classify through it, then key it and run their setup on that same
  connection.
- `apply_install_encryption_to_conn_with_backup` reads through its caller's
  connection.
- `attach_with_install_key` reads through a short-lived connection on the shard
  that runs no SQL and is closed before the ATTACH.

The classes are EstateEncryption's `detectEstateFileState` /
`detect_estate_file_state`, unchanged, including the `Empty` rule that checks
both `-wal` and `-journal`; only the admission open reads `Empty` by its
`-wal`-only rule (step 5). A symbolic link is classed ciphertext without being
read: Rust refuses it first, and Swift reaches the same symlink refusal (I-29,
R-46). Every refusal keeps its text and order (R-32, R-38, R-46, R-55, R-93,
R-123). When an ordinary constructor's first open fails with the
process-initialisation refusal, no SQLite connection can exist in the process,
so no lock can be lost: it classifies with `detectEstateFileState` /
`detect_estate_file_state`, and its open step then returns that refusal after
the refusals that come before it. Any other failed open classifies as ciphertext (absent when
nothing is at the path any more), as EstateEncryption does for a file it cannot
open.

Why the connection's own file: classifying before any lock is taken would also
need proof that no connection in the same process holds the file. That cannot
be proved, since another connection in the process may already hold it, which
is the case this rule exists for. A read through SQLite's own file is safe
whatever else the process holds.

**B-36 (index-drop window: `withIndicesDropped` / `with_indices_dropped`):** a
bulk load into an indexed table pays for every index on every row it writes.
The window drops named indices for its body and recreates them when it closes,
so the load writes the table alone and each index is built once, from the
loaded rows. `<op>` below is `withIndicesDropped` in Swift and
`with_indices_dropped` in Rust; every other text is identical in both ports,
except two: the body error quoted after a recreate failure, which each port
renders in its own form (below), and any other error raised before a statement
runs, which Swift renders with `String(describing:)` and Rust with `Display`.
A `backendError`'s own text, a `transactionEnded`'s own detail and SQLite's own
message (`sqlite3_errmsg`) for a failed statement are the same in both ports.
When the window's own statement fails, the error carries SQLite's message even
if SQLite ended the enclosing transaction; that transaction is then marked
ended (B-2c).
- Declared index: an index is declared on a storage when a schema declaration
  carrying it in `indices` was registered by this storage instance: by
  `open(schema:)` / `open` and `migrate` (the full schema after it is applied),
  and by `openExisting` / `open_existing`.
  The first declaration of a name wins, and names compare exactly
  (case-sensitive). The rollback of an enclosing transaction un-registers an
  index that `open` or `migrate` registered inside it; a
  registration by `openExisting` is not undone, in both ports alike: a name
  that `openExisting` also declared stays declared after that rollback, with
  the declaration `openExisting` gave first.
- Refuse first: an admitted storage that is not activated refuses before any
  name is checked (below). Then every name is checked, in the order given,
  before any DDL, after any other task's open transaction has ended, against
  the registry its COMMIT or ROLLBACK left. The first failing name is reported,
  nothing is dropped and the body does not run:
  - a name not declared fails with `invalidQuery` / `InvalidQuery`, detail
    `<op>: index "<name>" is not declared on this storage`;
  - a declared UNIQUE index fails with `invalidQuery` / `InvalidQuery`, detail
    `<op>: index "<name>" is UNIQUE; dropping it would let duplicates in`.

  A name given twice counts once. An empty list runs the body. In Rust a
  poisoned connection lock at entry fails with `BackendError`
  `<op>: the connection lock is poisoned`.
- The window: per distinct name, one gated write reads the name's open-window
  count on this storage, runs `DROP INDEX IF EXISTS "<name>"` when the count is
  0, and raises the count only after the DROP succeeded; the count and the DDL
  are never separated by a suspension or a lock release. No lock or write turn
  is held while the body runs. Windows nest: a name stays dropped until the last
  open window naming it closes.
- A failed DROP leaves that name's count unchanged, closes the names this window
  opened so far (as below), and fails with `backendError` / `BackendError`
  `<op>: drop index "<name>" failed: <error text>`, followed by
  `; recreate index "<name>" failed: <error text>` for the first of those
  closes that failed; the body does not run.
- Close, on success and on failure of the body: per distinct name this window
  opened, one gated write lowers the count and, when it reaches 0, runs that
  declaration's `CREATE [UNIQUE] INDEX IF NOT EXISTS …` in the same write. The
  count goes down even when the CREATE fails or the gated write is refused
  (then no CREATE runs and the name stays dropped), and every name is attempted
  after one fails. Only the names this window named are recreated: an outer
  window's names stay dropped, and the registry can hold an index whose table a
  later migration dropped.
- Error precedence (the recreate-failure rule): the body's result, value or
  error, comes back unchanged only when every recreate succeeded. A recreate
  failure is always reported: the call fails with `backendError` /
  `BackendError` `<op>: recreate index "<name>" failed: <error text>` for
  the first failing name, and when the body also failed the text ends with
  `; the block failed first: <body error>` (Rust `Display`, Swift
  `String(describing:)`).
- A panic unwinding out of the Rust body, or out of a drop step, closes the
  window as a failure does (counts lowered, the last window's names recreated,
  every name attempted), clears the connection lock's poison and propagates; the
  close takes a poisoned lock as it is, and a recreate failure there has no
  caller to reach.
- A declared index whose table a later migration dropped stays declared: a
  window on it drops nothing, its CREATE fails, and the call reports the
  recreate failure.
- Nesting with B-24: the window is independent of `withBulkWrites` and
  `withDeferredCheckpoints` / `with_bulk_writes` and
  `with_deferred_checkpoints`, nested either way.
- A crash inside the window leaves the index absent on disk until the next
  ladder run that runs a hop for the declaring kit's schema. That run creates
  every declared index of the schema `IF NOT EXISTS` (I-7, ADR 0219), so an
  index another kit's schema declares heals at that kit's next hop. An open,
  `migrate` or `migrateSchema` at the declared version runs no DDL and does not
  heal, and neither do `openExisting` / `open_existing`, admission (B-35) or
  `activate()`. The storage layout upgrade creates no kit index.
- A ladder run that runs a hop inside the window, for a schema that declares a
  dropped index, recreates it mid-window; callers must not run one there.
- An admitted storage (B-35) refuses the window with the not-activated
  `backendError` / `BackendError` before any name is checked; the body does not
  run.
- Backends: InMemory and PostgreSQL keep the protocol default, which runs the
  body unchanged for any names. PostgreSQL has no override because its
  `DROP INDEX` would lock a shared server. A storage that wraps another forwards
  `<op>` to the storage it wraps, or the caller gets the default.

**B-37 (recorded-version probe, SQLite only; ADR 0284):** Swift
`probeRecordedVersion(atPath:kitID:key:)` and Rust `probe_recorded_version(path, kit_id, key)` tell a tool what a
store file records without opening it as a storage. The answer is the same in both ports, and the call never throws:
1. `recorded(layoutVersion:kitVersion:)` / `Recorded { layout_version, kit_version }`: the file is a store. The
   layout version is the ledger row `persistence-kit-layout` and the kit version is the row for the given kit, each
   0 when its row is absent. A store with `_storagekit_audit` and no ledger (a pre-ledger store) answers 0 for both,
   as B-33's absent reads 0. Both ports read the stored INTEGER as a 64-bit value, exactly, with the probe's own
   reader; the open paths keep B-33's widths. An empty `-wal` beside the file does not stop a recorded answer.
2. `notAPersistenceKitStore` / `NotAPersistenceKitStore`: nothing is at the path and no `-wal` or `-journal`
   that is not empty lies beside it; the file is empty; or it is a readable database with neither the ledger nor
   `_storagekit_audit`, the same test the open's `notAPersistenceKitStore` refusal uses. A new store has recorded
   nothing, so an empty file answers this too.
3. `uncertain(reason:)` / `Uncertain { reason }`: the probe cannot answer without doing something it must not do.
   That covers:
   - a `-wal` or a `-journal` beside the file that is not empty, the main file present or not: reading past it
     without recovery could report an old version, and recovery is a write;
   - a file whose header says WAL mode where the read would create a `-shm`, or would change one that is there:
     a `-shm` that is present is not by itself uncertain, provided the read leaves it byte-identical;
   - an encrypted or unrecognised file and no key given, or a key the cipher check rejects;
   - a key that is not 32 bytes (a nil or empty key means no key);
   - a lock held by a writer: the probe does not wait;
   - a stored version that is not an integer, with B-33's text;
   - any other failure to read the path, permission refused included.
   The reason is display text naming the cause. It never carries the key or the path; the caller has the path.

How the probe reads: one SQLite connection of its own, read-only, with a busy timeout of 0, so a writer's lock
answers `uncertain` at once. A zero-length main file answers before any connection opens. The connection's form
depends on what lies beside the file (ADR 0288):
- When `lstat` finds no `-wal`, `-shm` or `-journal`, the connection opens with `immutable=1`, so SQLite creates no
  `-shm` and takes no lock. Right after the read the probe runs `lstat` again. If any of the three now exists, or the
  main file's size or modification time has changed, the answer is `uncertain`: a writer came in during the read.
- Otherwise it opens read-only with `readonly_shm=1`, under the sidecar rules above.

No other read-only open exists in either port; this connection goes through the open gate like every other SQLite
open (B-35, "The other open paths and the lock rule"), and it is not a storage. A SHARED lock held for one read
statement and released before the probe returns is allowed. What the probe never does: write to the file or beside
it, create a `-wal`, `-shm` or `-journal`, switch the journal mode, roll back or check-point a journal, take a
RESERVED, PENDING or EXCLUSIVE lock, wait for a lock, hold any lock across statements, or read, mint, restore or
write a key (`db.key`, EstateEncryption's install key or any backup). The key it uses is the one it is given; a plaintext file
is read without it. After the call the main file and every file beside it are byte-identical and no file has been
added; a case where the read could not keep that promise answers `uncertain` (ADR 0286).
PostgreSQL and InMemory have no probe: neither is a file a tool can hold.
Status: not built; PersistenceKit builds it in both ports when the orchestrator orders it.

## § 6: Error model (conceptual)

Errors are surfaced as `StorageError` (Swift) / `StorageError` (Rust).

| Category | Trigger | Recovery posture |
|---|---|---|
| `backendUnavailable` | backend cannot be opened/reached | abort; fix configuration |
| `schemaMismatch` | on-disk schema version ≠ expected | migrate, or surface to operator |
| `migrationFailed` | a migration step threw | inspect `currentSchemaVersion(for:)` (or no-arg for global), fix migration, retry forward |
| `constraintViolation` | unique/PK/check constraint hit | surface to caller; caller adjusts data |
| `poolExhausted` | no connection within `connectionTimeout` | retry per caller policy (Q6) |
| `transactionConflict` | serialization/lock conflict | retry the transaction |
| `transactionEnded` | the block's open transaction ended after a failed statement (B-2c): SQLite rolled it back underneath the block, or a PostgreSQL statement in it failed and the server aborted it | the block's work is rolled back; fix the cause (disk space, I/O, the failing statement), then rerun the block |
| `typeMismatch` | column value type ≠ declared `ColumnType` | abort; caller fix |
| `rowNotFound` | keyed read found no row | surface; not always fatal |
| `duplicateKey` | insert collided on key (PostgreSQL: SQLSTATE 23505, both ports) | surface; caller may upsert |
| `invalidQuery` | malformed predicate/query for backend | abort; programmer error |
| `appendOnlyViolation` | UPDATE/DELETE on append-only table (PostgreSQL: the trigger's SQLSTATE P0001, both ports) | abort; programmer error (B-8) |
| `backendError` | underlying driver error, wrapped | inspect `underlying`; backend-specific |
| `corruptStoredValue` | stored text cannot be parsed to declared column type | log and skip (corpus scans) or abort (point lookups); the snapshot registry list and the GC pin always throw (B-28) |
| `invalidConfiguration` | configuration invalid for current platform/runtime, or a PostgreSQL connection string the parser refuses (I-9a) | abort; fix configuration |
| `featureGated` | feature surface exists but is gated off pending prerequisites | caller checks feature availability; wait for gate lift |
| `sqliteInitializeFailed(rc: Int32)` / `SqliteInitializeFailed { rc: i32 }` | the process's first `sqlite3_initialize()` failed; the open is refused before a handle or connection exists (B-12, R-272) | no handle to close; do not retry in this process; restart before opening again |
| `undeclaredColumn(table:column:)` / `UndeclaredColumn { table, column }` | a projected read (a non-empty column list, on a row store or a dataset `queryRows`) names a column the table's declaration does not declare (I-3b, B-18, S-190); refused before any SQL is issued on a row store, and before the row SELECT on a dataset `queryRows` (catalog reads may precede it there) | abort; caller fix: name only declared columns, or pass an empty or nil list for a full read |

Concrete enum shapes (Swift cases, Rust variants) live in INTERFACE § 4.

## § 7: Conformance requirements

**C-1 (backend equivalence):** all three backends pass one shared
fixture suite (200+ seeded operations across schema, migration, row I/O,
all `StoragePredicate` cases, blob I/O, the vector-storage accommodation
fixtures (vector-payload round-trip, ≥1k bulk hydration, count, delete,
I-1a/B-9), audit ordering, transactions, concurrency, and error
paths) with identical *observable* results, same query results, same
error categories for the same invalid inputs, same projection output.
"Identical" is observable, not byte-identical at the file layer (Q8).

**C-2 (predicate coverage):** every `StoragePredicate` case (logical,
comparison, the NULL and text tests, and all four bitmap operators) compiles and executes on
every backend with the semantics in B-6 and the NULL rule in I-5; `isText` over text and blob cells,
and the bitmap operators over text, blob and float cells, return the same rows on SQLite and InMemory; `like` returns the same rows on
every backend under B-30 (the conformance runners' LIKE fixtures, row store
and dataset store).

**C-3 (generated-column parity):** every `GeneratedExpression` produces
the same integer result whether rendered to SQLite DDL, PostgreSQL DDL,
or evaluated in-memory (B-7).

**C-4 (migration forward-only):** migrating forward through a sequence
applies each migration in its own transaction and records the version;
an injected mid-sequence failure leaves the schema at the last committed
version (I-7).

**C-5 (audit idempotence):** appending the same `(eventID, hlc)` twice,
directly or via `appendBatch`, yields one stored event; iteration order
is HLC-monotonic (I-6, B-10).

**C-6 (append-only enforcement):** UPDATE or DELETE against an
append-only table fails with `appendOnlyViolation` on every backend;
INSERT succeeds (B-8).

**C-7 (date storage):** a round-tripped `TypedValue.timestamp` is stored
as ISO-8601 text and reads back equal (I-3).

**C-7a (fingerprint storage):** one fingerprint, the `ascending-bytes` row of
`Tests/Conformance/postgres_bind_values.tsv` (every byte distinct, so it shows
both block order and byte order within a block), is stored as the same 32 bytes on SQLite and PostgreSQL in
both ports, its wire bytes (B-21), and reads back equal on every backend.

**C-9 (cache transparency):** a backend with caching enabled produces
identical observable results to the same backend with caching disabled
for the same operation sequence. The cache is a performance
optimization only; it must never change semantics.

**C-10 (cache sensitivity gate):** rows with `(provenance >> 4) & 0x7`
at or above the configured threshold are verified absent from the
cache after admission attempts. Secret-level rows (raw 3) are never
present in the cache regardless of threshold setting. Rows without a
`provenance` column are verified present in the cache after admission.

**C-8 (cross-port parity):** every backend (InMemory, SQLite, and
PostgreSQL) produces identical observable results in the Swift and Rust
ports for the same fixture sequence: value round-trip, predicate
evaluation, schema declaration, blob I/O, audit ordering, generated
columns, append-only enforcement, transaction commit/rollback, and the
vector-storage accommodation fixtures (vector-payload round-trip, bulk
hydration, count, delete). The Rust port proves this with a
backend-agnostic conformance suite driven by a `Factory` over each
backend; PostgreSQL runs against one live database when `PERSISTENCEKIT_PG_URL`
is set, resetting its non-system schemas other than `public` before each factory call (I-9, I-9a).

**C-11 (introspection field isolation):** SQLite-specific fields
(`pageSize`, `pageCount`, `freelistPageCount`, `walFrameCount`) are nil
on PostgreSQL and InMemory backends. PostgreSQL-specific fields
(`cacheHitRatio`, `transactionCommitCount`, `transactionRollbackCount`,
`deadlockCount`, `lockContention`) are nil on SQLite and InMemory
backends. InMemory-specific fields (`rowCount`, `blobCount`) are nil on
SQLite and PostgreSQL backends. No backend populates a field it does not
own.

**C-12 (admission open, SQLite, both ports; B-35):** twin gates G3 to G9
and the zero-length-main, configuration and busy-timeout gates below (a gate
marked as one port's has no twin), in
`Tests/PersistenceKitSQLiteTests/AdmissionOpenTests.swift` (Swift; the gates are also in
`AdmissionOpenTests+PathBoundary.swift`, `+WritesBeforeActivate.swift` and
`+ZeroLengthMain.swift`) and
`rust/tests/admission_open_tests.rs` (Rust) unless a gate names another file:
- G3, a refused admission of a rollback-journal file (bytes 18-19 `01 01`):
  `admittedFileState` is `plaintext(journal: rollback)`; after `admit`, the reads
  of B-32 and B-33 and the drop, the sha256 is equal, bytes 18-19 are still
  `01 01`, and no `-wal`, `-shm` or `-journal` exists.
- G4, the admission's close keeps a crashed writer's WAL frames: the rows in the
  `-wal` are visible to the admitted storage, and after the drop the main-file
  and `-wal` hashes are unchanged.
- G5, `admit` on an absent file and under an absent parent returns `nil` /
  `None` and creates neither.
- G6, on an admitted rollback-journal file a write before `activate()` throws
  `backendError` and leaves the hash unchanged; after it, bytes 18-19 read
  `02 02`, `journal_mode` is `wal`, `foreign_keys` is 1, and the write succeeds.
- G7, keyed: G3 and G5 with a configured key. Rust also: an install-key estate
  admitted with `db.key` present writes nothing beside the file (the listing and
  the mtimes of `db.key` and its backup are unchanged); with `db.key` absent and
  a backup record present, `admit` refuses with `BackendUnavailable` and creates
  neither `db.key` nor a backup.
- G8, before `activate()`: `open(schema:)` and `migrate` throw `backendError`
  (Rust: `open` of the estate's own kit and of a new kit, and `migrate`), and on
  Swift `performMaintenance()` and `normalizeGeometry()` do too; the file is
  unchanged (Rust: byte-identical, with no sidecar). Swift
  `g8AdmittedStorageRefusesBracketsAndMaintenanceWritesBeforeActivate` and Rust
  `g8_admitted_storage_refuses_brackets_and_maintenance_writes_before_activate` extend it
  to both checkpoint brackets and the index-drop window of B-36 (each refused
  before its body runs) and the kit
  rename, ladder replay, audit chronology repair and shard merge, each with the
  not-activated text, and Rust adds physical maintenance
  (`MaintenanceError::BackendFailure`). Swift runs its gate on a WAL estate
  whose `-wal` holds a crashed writer's frames: the main file, the `-wal` and
  the shard stay byte-identical. Rust runs the maintenance gate on such an
  estate (the main file and `-wal` byte-identical while open and after the
  close), and the bracket and writer gates on a rollback-journal file
  (byte-identical, no sidecar, and the shard path never created). Swift
  `testCheckpointWALRefusesAdmittedNotActivated` and Rust
  `checkpoint_wal_refuses_admitted_not_activated` (integration group) refuse the on-demand
  checkpoint in both modes with the not-activated text.
- G9, `admit` on a zero-byte file reports `empty` / `Empty` and leaves it zero
  bytes.
- Twin write and ordering gates (Swift / Rust):
  `emptyDatasetAppendBeforeActivateIsRefused` /
  `empty_dataset_append_before_activate_is_refused`;
  `emptyAuditBatchBeforeActivateIsRefused` /
  `empty_audit_batch_before_activate_is_refused`;
  `datasetCreateAndDropBeforeActivateAreRefusedEvenWhenNoOp` /
  `dataset_create_and_drop_before_activate_are_refused_even_when_no_op`;
  `rowBlobAuditAndDatasetWritesBeforeActivateAreRefusedAndLeaveMainAndWALUnchanged` /
  `row_blob_audit_and_dataset_writes_before_activate_are_refused_and_leave_main_and_wal_unchanged`;
  `keyedWALEstateWritesBeforeActivateLeaveMainAndWALUnchanged` /
  `keyed_wal_estate_writes_before_activate_leave_main_and_wal_unchanged`;
  `transactionBeforeActivateIsRefusedAndItsCallbackDoesNotRun` /
  `transaction_before_activate_is_refused_and_its_callback_does_not_run`;
  `secondWALCheckRunsBeforeTheKeyDecision` /
  `open_step_gates::second_wal_check_runs_before_the_key_decision`;
  `everyWritePathWorksAfterActivate` / `every_write_path_works_after_activate`.
- A zero-length main file beside a committed `-wal`. The fixture builds an
  estate, commits rows into its `-wal` from a connection that closes without a
  checkpoint, then truncates only the main file to zero bytes. In every gate the
  main file stays zero bytes and the `-wal` stays byte-identical (Swift by
  sha256, Rust by its bytes). Admit with a configured key (Swift
  `zeroLengthMainBesideCommittedWALKeyedAdmitIsNotEmpty`, which also requires
  that no admitted storage reports `empty`; Rust
  `zero_length_main_beside_committed_wal_keyed_admit_is_not_empty`)
  and, Rust only, with the install key and `db.key` present
  (`zero_length_main_beside_committed_wal_install_key_admit_is_refused`): Rust
  requires `BackendUnavailable` whose reason names the shape and says nothing
  was changed. Swift
  `zeroLengthMainBesideCommittedWALIsRefusedByAdmit`, plaintext and keyed:
  `admit` throws `backendUnavailable` whose reason names the path and the shape
  and says nothing was changed, with the set of sidecars unchanged.
- A zero-length main file beside an empty `-wal` that is not a single-link
  regular file (Swift
  `zeroLengthMainBesideAnEmptyWALThatIsNotASingleLinkRegularFileIsRefused`,
  Rust
  `zero_length_main_beside_an_empty_wal_that_is_not_a_single_link_regular_file_is_refused`):
  for each of two shapes, the `-wal` a symbolic link to an empty file and the
  `-wal` an empty regular file with a second hard link, `admit` (plaintext)
  throws `backendUnavailable` / `BackendUnavailable` whose reason names the
  path and the shape and says nothing was changed.
  After each call the main file is still zero bytes, the `-wal` keeps its
  `lstat` file type and link count, and the file it reaches is still empty.

The configuration and busy-timeout gates:
- Configuration refusals (Swift
  `admissionRefusesANonSQLiteBackendAsInvalidConfiguration` and
  `admissionRefusesPathsThatNameNoEstateFile`, Rust
  `admission_refuses_a_non_sqlite_backend_as_invalid_configuration`
  and `admission_refuses_paths_that_name_no_estate_file`): an
  in-memory and a PostgreSQL backend, and a SQLite path that names no estate
  file, are `invalidConfiguration` / `InvalidConfiguration` from admission.
  Swift's paths are `:memory:` relative to the working
  directory and `:memory:` under a real parent as a file URL and as a directory
  URL. Rust's are the empty path, `:memory:`, `:memory:` under a real parent
  with and without a trailing separator, and three `file:` URIs
  (`file::memory:`, `file:<dir>/estate.sqlite`, and the same with
  `?mode=memory&cache=shared`). For the paths, nothing is created in the estate
  directory, and Rust also checks that no backup record was created.
- Busy-timeout bounds. Swift
  (`Tests/PersistenceKitSQLiteTests/BusyTimeoutBoundsTests.swift`,
  `millisecondsClampWithoutTrapping` and `everyOpenPathTakesTheBoundAndAgrees`):
  the conversion gives 0 for negative values, NaN, -infinity and zero,
  `Int32.max` for +infinity, 1e20 seconds and exactly `Int32.max` milliseconds,
  and truncates a value in range to whole milliseconds; with each of -1, NaN,
  +infinity and 1e20 seconds, the ordinary open, `admit` before and after
  `activate()` return normally and read back the same `PRAGMA busy_timeout`.
  Rust: the unit test
  `sqlite::admission::tests::milliseconds_clamp_without_trapping`
  (in `rust/src/sqlite/admission.rs`) pins the same mapping, and
  `every_open_path_takes_the_bound_and_agrees` runs each of -1, NaN,
  +infinity, -infinity, 1e300 and 2,147,484 seconds through admission and the
  ordinary open and write without a panic. It reads the effective timeout back
  through the test seam `SqliteStorage::busy_timeout_millis()` (`PRAGMA
  busy_timeout` on the storage's own connection; INTERFACE § 2): 0 for values
  that are not positive and `i32::MAX` for the others, on `admit` before and
  after `activate()`, and on a first and a second ordinary open of one file.

## § 8 (StorageIntrospection) DB-layer stats surface

`StorageIntrospection` is an optional-capability protocol, separate from
`Storage`, that each backend conforms to. Consumers discover it with
`as? StorageIntrospection`; existing `Storage`-only callers are
unaffected. Its single method `stats(now:)` returns a closed value struct
`StorageStats` with backend-specific subsets of fields populated; fields
not relevant to the queried backend are nil.

### Invariants

**I-15 (additive only, no impact on Storage):** `StorageIntrospection` is
declared as a separate protocol. `Storage` does not require it and is
not modified. Every existing `Storage` call site compiles unchanged.

**I-16 (deterministic timestamps):** `stats(now:)` accepts a `now: Date`
parameter (Swift) / `now_secs: i64` (Rust). Neither port calls
`Date()` / `SystemTime::now()` internally. Callers inject the timestamp.

**I-17 (optional-or-zero field discipline):** every field in `StorageStats`
that is not meaningful for a given backend is nil. Fields that are
present are always non-negative numeric values; there are no sentinel
values like -1. The single exception is `logicalSizeBytes`, which is
always populated and is always ≥ 0.

**I-18 (WAL frame count via filesystem, not checkpoint):** the SQLite
backend reads WAL frame count from the WAL file's size on the
filesystem (`pageSize + 24` bytes per frame after a 32-byte WAL header)
rather than calling `PRAGMA wal_checkpoint`, which would acquire a lock.
If the WAL file does not exist (WAL mode not yet entered), the value is
0.

**I-19 (rollback counter survives rollback):** the InMemory backend
tracks rollback count outside its snapshotted `State` struct. The
counter increments even when the transaction's snapshot is restored;
restoring the snapshot does not reset the counter.

### `StorageStats` fields

| Field | Swift | Rust | Populated by |
|---|---|---|---|
| Logical DB size (bytes) | `logicalSizeBytes: Int64` | `logical_size_bytes: i64` | All backends |
| Page size (bytes) | `pageSize: Int?` | `page_size: Option<i32>` | SQLite only |
| Page count | `pageCount: Int?` | `page_count: Option<i32>` | SQLite only |
| Freelist page count | `freelistPageCount: Int?` | `freelist_page_count: Option<i32>` | SQLite only |
| WAL frame count | `walFrameCount: Int?` | `wal_frame_count: Option<i32>` | SQLite only |
| Cache-hit ratio | `cacheHitRatio: Double?` | `cache_hit_ratio: Option<f64>` | PostgreSQL only |
| Transaction commit count | `transactionCommitCount: Int64?` | `transaction_commit_count: Option<i64>` | PostgreSQL only |
| Transaction rollback count | `transactionRollbackCount: Int64?` | `transaction_rollback_count: Option<i64>` | PostgreSQL/InMemory |
| Deadlock count | `deadlockCount: Int64?` | `deadlock_count: Option<i64>` | PostgreSQL only |
| Lock contention | `lockContention: Bool?` | `lock_contention: Option<bool>` | SQLite, PostgreSQL |
| Row count | `rowCount: Int?` | `row_count: Option<usize>` | InMemory only |
| Blob count | `blobCount: Int?` | `blob_count: Option<usize>` | InMemory only |
| Captured at | `capturedAt: Date` | `captured_at_secs: i64` | All backends |

### Per-backend sourcing

**SQLite:** `PRAGMA page_size`, `PRAGMA page_count`, `PRAGMA freelist_count`.
WAL frame count: filesystem stat of `<db-path>-wal`; formula
`(fileSize - 32) / (pageSize + 24)` when `fileSize > 32`, else 0.
Lock contention: probe `PRAGMA schema_version`; if the connection gets
`SQLITE_LOCKED`, `lockContention = true`.
`logicalSizeBytes = pageCount * pageSize`.

**PostgreSQL:** `pg_database_size(current_database())` for `logicalSizeBytes`.
`pg_stat_database WHERE datname = current_database()` for `blks_hit/(blks_hit+blks_read)` (cacheHitRatio),
`xact_commit`, `xact_rollback`, `deadlocks`.
`pg_locks WHERE NOT granted` count > 0 for `lockContention`.

**InMemory:** `logicalSizeBytes` = sum of all stored blob payload byte counts.
`rowCount` = total rows across all tables.
`blobCount` = count of stored blob keys.
`transactionRollbackCount` = lifetime count of transactions that returned
`Err` / threw (tracked outside `State` per I-19).

## § 9: Self-Report Telemetry

Invariants that govern the telemetry surface wired
to `StorageIntrospection` / `StorageStats`.

**T-1 (off by default):** `Intellectus.isEnabled` / `Intellectus::is_enabled()`
is `false` at process start. No metrics are emitted unless the operator
explicitly enables monitoring. The telemetry path must never fire in test
harnesses or production estates unless opted in.

**T-2 (zero cost when disabled):** when monitoring is disabled, every call
to `reportStorageStats` / `report_storage_stats` costs exactly one
`AtomicBool` load + branch (~1 ns). No lock, no heap allocation,
`stats(now:)` / `stats(now_secs)` is not called.

**T-3 (caller-supplied timestamp):** the `now: Date` / `now_secs: i64`
parameter is always injected by the caller. Neither Swift nor Rust
implementations call `Date()` / `SystemTime::now()` internally.
This is an instance of the global determinism rule: no engine calls a
wall clock.

**T-4 (results unchanged):** `reportStorageStats` does not modify any
field of `StorageStats`, does not alter backend state, and does not change
the value returned by a subsequent `stats(now:)` call with the same
timestamp. The telemetry call is observationally equivalent to a no-op
from the storage layer's perspective.

**T-5 (telemetry errors are silent):** if `stats(now:)` throws (Swift) or
returns `Err` (Rust), the error is logged at warning level (Swift OSLog) or
silently dropped (Rust) and no metrics are emitted. Telemetry must never
propagate an error to the caller or degrade the caller's execution path.

**T-6 (nil / None fields skipped):** only non-nil (Swift) / non-None (Rust)
`StorageStats` fields produce emitted metrics. Backends that do not support
a field (e.g., InMemory does not support WAL fields) do not emit those
metrics. This prevents misleading zero values and keeps the metric stream
backend-specific without a dispatch table.

**T-7 (metric namespace):** all metrics use the `persistence.db.*` prefix.
Tag contract: every metric carries `"kit": "PersistenceKit"` and
`"estate": <estateID>`. Full metric list in INTERFACE § 12.

**T-8 (layering):** IntellectusLib is the telemetry floor. Its Rust crate
(`intellectus-lib`) and Swift package (`IntellectusLib`) carry zero
intra-repo dependencies. `PersistenceKit → IntellectusLib` is
downstream→upstream; the dep direction does not invert the kit topology.
Authority for the Package.swift / Cargo.toml addition:
`the package-dependency rule`.

## § 10 (RowKeyDerivation) public derivation contract

`RowKeyDerivation` (Swift: `public enum RowKeyDerivation`; Rust: `pub fn
deterministic_row_key`) is the public utility for deriving the RowKey that
the storage layer assigns to a single-column TEXT-primary-key row. It is
the mechanism behind gap-5 deterministic row minting and is exposed as
public API so consumers such as LocusKit can compute a row's `rowId` for
use in audit events without querying the storage layer.

**D-1 (storage agreement):** `RowKeyDerivation.deterministicRowKey(from:)` /
`deterministic_row_key` returns the SAME value the storage layer assigns as
the `RowKey` of a single-column TEXT-primary-key row whose id is `stringId`
/ `string_id`. This contract holds on every backend (SQLite, InMemory,
PostgreSQL). The gate test in `RowKeyDerivationAgreementTests` (Swift,
LocusKit test target) and `row_key_public_api_agreement_tests.rs` (Rust,
PersistenceKit) verifies this invariant for the SQLite backend.

**D-2 (UUID pass-through):** when the id string is UUID text, exactly 36 bytes
of hyphenated hex in either letter case (`RowKeyDerivation.uuid(fromText:)` /
`parse_uuid_text`, LOCUSKIT_SPEC B-7c), the function returns that UUID
unchanged. The caller does not need to pre-parse. The simple, braced and urn
forms of a UUID and a hyphenated UUID followed by NUL and more are not UUID
text in either port. Both ports' SQLite backends bind and read a `.text` value
whole, a NUL and what follows it included (I-3c), and the delete path of a
single-column TEXT key announces `deterministicRowKey` / `deterministic_row_key`
of the stored text, the key the insert announced (Swift `fetchMatchingRowKeys`,
Rust `fetch_matching_keys`).

**D-3 (stable derivation for non-UUID ids):** when the id string is not UUID
text, the function derives a stable UUID from SHA-256 of the string
bytes (first 16 bytes, version nibble set to 0x50, variant bits set to
0x80). The same input always produces the same output across languages,
machines, and time.

**D-4 (fail-loud on empty string):** an empty id is a data-quality violation.
Both ports fail loudly: `assertionFailure` + `OSLog` fault in Swift;
`debug_assert!` + `eprintln!` in Rust. The random-fallback branch executes
only for the degenerate input; it does not affect any well-formed PK value.

**D-5 (id spellings):** `RowKeyDerivation.idSpellings(fromText:)` /
`id_spellings_from_text` give the stored spellings a lookup accepts for an id
held as text: the text as given first, then, when it is UUID text (D-2), its
uppercase form (what Swift writes) and its lowercase form (what Rust writes),
without repeats. A UUID with no hex letter has one form. Any other text has
only the spelling as given, so a non-UUID id never matches an id that differs
in case. Both ports return the same list in the same order.

**Scope:** single-column TEXT primary keys only. This function is not called
for `.uuid`-typed primary keys or composite PKs. A composite PK whose first
column holds no UUID resolves its RowKey with `compositeRowKey` /
`composite_row_key` (encoding v1, INTERFACE "RowKeyDerivation"), whose
cross-port vectors both ports' tests assert. A primary key of exactly one
column declared int resolves its RowKey with `integerRowKey` /
`integer_row_key` (integer encoding v1, INTERFACE "RowKeyDerivation", R-375):
SHA-256 over the ASCII bytes `PersistenceKit.integerRowKey.v1`, one `0x00`
byte and the value as 8 bytes big-endian, with the D-3 version and variant
bits. Both ports' tests assert its cross-port vectors.

**Cross-port conformance gate:** `RowKeyDerivationConformanceTests.swift`
(PersistenceKitTests, Swift) and `row_key_derivation.rs::tests::shared_vector_*`
(Rust) assert the same hardcoded vectors independently. These are the
cross-port gate; the agreement tests above are the cross-seam gate (public
API vs. storage layer).

## § 11: Physical maintenance and storage recovery

Logical deletion and physical reclamation are separate. DELETE/DROP does not
prove that bytes were returned to the filesystem. The owning host establishes
exclusive maintenance access; the backend's own transaction check does not
establish whole-estate quiescence.

SQLite maintenance performs capacity preflight, applicable geometry preparation,
checkpointing, compaction and post-operation measurements while preserving
encryption and estate identity. Cancellation is honored at supported phase
boundaries, not promised in the middle of compaction. Failure or interruption
leaves the caller's reclamation obligation pending.

The capacity preflight reads the volume's available capacity as an Int64 byte
count. On macOS the Rust read takes CoreFoundation's conversion, so a reading
beyond the Int64 range (1e20) saturates to Int64.max, which the preflight reads as
room enough; it is not refused (ADR 0234). No real volume reaches that range, so
the Swift read, which takes Foundation's Int64, is not pinned against it.

The Swift geometry swap closes and reopens the estate file, and that reopen runs
the R-93 guard first (the open-path rules above), so a swap cannot create a new
estate beside an orphaned aside. The swap's reopen applies no key, because a geometry swap runs only on a plaintext estate, so it makes no cipher check (B-12, "The cipher check"). Rust has no geometry swap.

Reports distinguish estimated reclaimable bytes, actual database/WAL sizes
before and after, measured bytes reclaimed, and performed work from explicit
backend no-ops. Zero reclaimed bytes after successful maintenance is valid;
unsupported maintenance is not silently reported as successful disk recovery.
Hosts do not conceal compaction inside foreground reads or governor ticks.

## § 12: The Python surface

Python programs reach PersistenceKit through a command-line program built from
the Rust port, `persistencekit`, and a Python client module, `persistencekit`,
that runs it. The client uses the Python standard library only. It carries
the SQLite backend's behaviour, not the whole storage protocol (ADR 0038):

- **Open.** Open, or create, a SQLite store at a path, with WAL, as the Rust
  SQLite backend opens one (§ 5), in the plaintext configuration (mode 1 of
  `EstateEncryptionConfig`, with no row content encryption). The program never
  reads, mints or writes the install key; a file that is already ciphertext is
  refused. These are a program's own stores, not estates.
- **Migrate.** Apply a kit's schema declaration to the store under I-7, as the
  Rust SQLite `migrate` does. A new store is created at the declared version and
  runs no hop. An existing store below the declared version is refused with
  `FrozenSchemaRequiresMigration`, and the file is left unchanged; the other
  I-7 refusals apply as written there. The program never runs a hop: an
  existing store is upgraded only by `mootx01 upgrade` (ADR 0203). The kit's
  version is kept in its ledger row (on SQLite the `_storagekit_migrations` row
  keyed by the kit id), and the program reports the version that row holds
  after the call, on success and on a refusal.
- **Transact.** Run a list of statements with bound parameters in one
  transaction on the store's own connection, and return each statement's rows or
  change count. A failure rolls the whole list back. The statement runner is
  internal to the Rust crate; the `persistencekit` binary calls the public
  program entry point.

Each call is one run of the program: the request is one JSON document on its
standard input and the answer one JSON document on its standard output. A
refusal is the `StorageError` case name and its text, with a nonzero exit
status; the client raises it as a Python exception carrying both. Dates are
ISO 8601 text and booleans bitmap integers, as everywhere in the kit. The
program's flags and the JSON shapes are in PERSISTENCEKIT_INTERFACE, written
with the code. Its tests run the Rust behaviour through the program, and the
Python client's tests run against the built program (integration group).

## § 13: Many writers on one SQLite file

Some callers open one SQLite file from many processes at once, each through its
own `Storage`, and all of them write: Code Chi's tool databases, through
creator's `ccsrv-db` crate, are the first (ADR 0039). This section is what
PersistenceKit guarantees them, in both ports. Items 1, 5, 7 and 8 use what
exists; 2, 3, 4 and 6 are new. Each item is proven by a test in each port.

1. **An open that never creates the file.** `admit` returns `nil` / `None`
   when nothing is at the path and creates nothing (B-35). `activate()` makes
   the admitted storage writable; `activateFrozen()` / `activate_frozen()`
   keeps it read-only. The ordinary constructors
   (`SQLiteStorage(configuration:)`, `SqliteStorage::new`) are unchanged.
2. **The setup is checked.** Wherever PersistenceKit sets the busy timeout (the
   ordinary opens, the admission open, both Swift activations, Swift's reopens, the shard
   create), a failure to set it fails the open with `backendError` /
   `BackendError`, text `sqlite open: busy timeout: <SQLite's error>`; it is
   never discarded. After `journal_mode=WAL`, the open reads the mode that
   statement returns. Any mode other than `wal` fails the open with
   `backendError` / `BackendError`, text `sqlite open: journal_mode is <mode>,
   not wal`. The exception is an in-memory database, which answers `memory` and
   is accepted.
3. **The synchronous level is a setting.** `EstateConfiguration` gains it in
   both ports, beside `sqliteCacheSize` and `sqliteTempStore`: Swift
   `SQLiteSynchronous`, Rust `SqliteSynchronous`, with the cases `normal` /
   `Normal` (the default, the level every open sets today) and `full` / `Full`.
   Swift takes it as the `init` parameter `sqliteSynchronous` (default
   `.normal`). Rust sets it with the builder `with_sqlite_synchronous`, as
   `with_sqlite_cache_size` sets the cache size. How Rust holds the value is
   PersistenceKit's choice, provided no code in another package has to change.
   Swift's
   `replacingEncryption` and both ports' `queueSibling` / `queue_sibling` carry
   it. The level is set where `synchronous=NORMAL` is set
   today (the ordinary opens, either activation, Swift's reopens, the shard create).
   Then `PRAGMA synchronous` is read back, and an answer other than the level
   (1 for normal, 2 for full) fails the open with `backendError` /
   `BackendError`. On Apple platforms (Swift, and Rust built for an Apple
   target), `full` also sets `PRAGMA fullfsync = ON` and reads it back as 1, so
   a commit waits for the drive to write, not only to accept. PostgreSQL and
   InMemory ignore the setting. A relaxed bulk-write bracket (B-24) saves and
   restores the level it finds, so it restores `full` as it restores `normal`.
4. **Open and migrate in one transaction, refusing a newer schema.** A new
   member of the SQLite storage, Swift `SQLiteStorage.openAtomically(schema:)`,
   Rust `SqliteStorage::open_atomically(&schema)`, runs one `transaction` block,
   one `BEGIN IMMEDIATE` (B-3). In it, in order, it:
   - reads the kit's stored version by the rules of
     `currentSchemaVersion(for:)` (item 5);
   - refuses a stored version above the declared one with `schemaMismatch` /
     `SchemaMismatch` (`expected` the declared version, `actual` the stored
     one), before any DDL;
   - runs `open(schema:)`. From the block's owner, `open` runs inside the open
     transaction, and each hop nests as a savepoint (the transaction rule,
     B-2a), so the whole open commits or rolls back as one.

   This does not change I-7, which governs `open` and `migrate` called on their
   own: they still commit hop by hop, and over a newer stored version they still
   change nothing (I-7, "Final stamp"). The new call uses the nesting the
   transaction rule already defines (B-2a, S-50). When any step fails, no hop
   stays committed, and the file, the ledger and the registered declarations
   are as they were found. The write lock is taken before the version is read,
   so no other writer can change the schema between the check and the commit.
   It is refused on an admitted storage until `activate()`, as every
   transaction is, and the nesting rule of B-3 applies.
5. **A failed version read is an error, never 0.** This holds already (I-7,
   B-33 rule 4): `open`, `migrate`, `currentSchemaVersion(for:)` and
   `schemaLedgerVersion(for:)` throw on a failed or unreadable ledger read.
   Items 4 and 7 read through the same rules. Only an absent ledger, or a
   ledger with no row for the kit, reads as 0.
6. **A read-only snapshot.** A new member of the SQLite storage, Swift
   `SQLiteStorage.readSnapshot(_ block:)`, Rust `SqliteStorage::read_snapshot(block)`,
   runs its block in one read transaction:
   - It runs `BEGIN DEFERRED` and then reads `PRAGMA schema_version`, which
     starts SQLite's read transaction, so every read in the block sees the
     database as it stood at that point, whatever other connections commit
     meanwhile (WAL). The block ends with `COMMIT`.
   - The block receives a `StorageTransaction` handle, as `transaction` does.
     Every write in the block, through the handle or through the storage
     (schema and dataset DDL included), is refused before any SQL with
     `backendError` / `BackendError`, text `<operation>: refused inside a read
     snapshot`.
   - It takes no write lock. Writes to the same `Storage` from other tasks or
     threads wait for it to end, as they wait for any open transaction on the
     storage's one connection (B-2a).
   - It is allowed on an admitted storage that is not activated: it writes
     nothing. So `admit` and `readSnapshot` read an existing file without ever
     creating or changing it.
   - Opened inside a `transaction` block, and a `transaction` opened inside it,
     each throw `transactionConflict` / `TransactionConflict` at once, in both
     ports.
7. **A schema re-check inside a write.** No new member. The owner calls
   `currentSchemaVersion(for:)` / `current_schema_version_for` first in its
   `transaction` block and compares the answer with the version it was built
   for. On SQLite the read runs on the block's connection inside its
   `BEGIN IMMEDIATE` (B-2a, B-3), so no other writer can change the version
   before the block commits, and a mismatch the caller throws rolls the block
   back. A failed read throws (item 5). A test in each port proves the read
   inside a block returns the version the block itself has stamped, before it
   commits.
8. **The SQLite carries the write-ahead-log reset fix.** Both ports run the
   SQLCipher package's engine, SQLCipher 4.21.0 on SQLite 3.54.1 (§ 3), which
   is later than SQLite 3.52.0, the release that fixed the WAL-reset bug
   (PersistenceKit's preflight). The SQLite 3.39.4 creator cited is that of
   `libsqlite3-sys` 0.28 in an older tree. Nothing in the build changes, and no
   separate plain-SQLite build is added: it would leave estates on another
   engine and double the builds to keep.

The new surface is `sqliteSynchronous` with its builder, `openAtomically` and
`readSnapshot`. The last two belong to the SQLite storage alone: no `Storage`
protocol member is added, so no other conformer and no wrapping `Storage`
changes. Their signatures go in PERSISTENCEKIT_INTERFACE, written with the code.
