---
title: ObserverSink Specification
version: 4.0.0
status: active
date: 2026-12-28
description: The PersistenceKit-backed telemetry sink that persists IntellectusLib stat samples into an SQLite stats store, with schema, retention, and a monitoring on/off signal.
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/OBSERVERSINK_INTERFACE.md
  - docs/reference/PERSISTENCEKIT_SPEC.md
  - docs/reference/INTELLECTUSLIB_SPEC.md
---

# ObserverSink Specification

## 1. Purpose

`ObserverSink` is the reusable PersistenceKit-backed telemetry sink for the
MOOTx01 manager pipeline. It provides:

1. **`StatsStore`**: the SQLite stats store: schema, open, the control
   rows, inserts, the manager's read queries, retention, topology snapshots,
   and a health snapshot of the store's own storage.
2. **`PersistenceStatsSink`**: a `StatsSink` conformance that serialises each
   `StatSample` from `IntellectusLib` into the `StatsStore`.

`ObserverSink` provides the `emit → IntellectusLib → PersistenceKit store →
readback` pipeline: stat samples emitted through IntellectusLib are durably
persisted and can be read back from the SQLite stats store.

Both Swift and Rust ports ship together and are conformance-gated via matching
integration tests.

---

## 2. Module location

```
packages/libs/ObserverSink/
├── Package.swift                      ← Swift package (swift-tools-version:6.2, macOS 27 / iOS 27)
├── Sources/
│   ├── ObserverSink/
│   │   ├── StatsStore.swift               ← lifecycle + CRUD
│   │   ├── StatsStore+Schema.swift        ← schema (v7, four tables, four indices), no upgrade steps
│   │   ├── ObserverSinkError.swift        ← what open() throws
│   │   ├── StatsStoreAdmissionGate.swift  ← lifecycle state + admitted calls close() waits for (§4.5)
│   │   └── PersistenceStatsSink.swift     ← StatsSink conformance
│   └── ObserverSinkSchemaMigrations/      ← upgrade target, not linked by the library (§5)
│       ├── upgradeStatsStore.swift        ← the one public upgrade routine
│       ├── StatsStoreUpgrade.swift        ← its from/to result
│       ├── StatsStoreLadder.swift         ← the migration ladder
│       ├── applyMonitoringStep.swift      ← the monitoring-default step (§6)
│       └── MonitoringMigrationArm.swift   ← the step's arm table (§6)
├── Tests/
│   ├── ObserverSinkTests/                         ← unit group
│   │   ├── ObserverSinkConformanceUnitTests.swift ← the schema version
│   │   ├── MonitoringMigrationArmTests.swift      ← the migration arm table
│   │   ├── SchemaLadderEndTests.swift             ← the migration ladder ends at schemaVersion
│   │   ├── StatsStoreAdmissionGateTests.swift     ← admission by state; close waits
│   │   ├── StatsStoreLifecycleUnitTests.swift     ← the not-open refusal predicate, the upgrade instruction text
│   │   └── TestSupport.swift                      ← shared test helper (no tests)
│   └── Integration/ObserverSinkIntegrationTests/  ← integration group
│       ├── ObserverSinkConformanceTests.swift
│       ├── SeedRaceAndTagBytesTests.swift         ← seed-race cases R1-R3, tag byte vectors V1-V6, D1
│       ├── StatsStoreLifecycleTests.swift
│       ├── StatsStoreUpgradeTests.swift           ← open() refusal and the upgrade routine
│       ├── TimestampMillisecondTests.swift
│       ├── FirstCallLatch.swift                   ← shared test helper (no tests)
│       ├── StatsStoreTestError.swift              ← shared test helper (no tests)
│       ├── TestSupport.swift                      ← shared test helpers (no tests): upgradeTestURL, prepareCurrentUpgradeFixture, refuseLedgerStamp
│       ├── migrationRows.swift                    ← control-table reader
│       ├── readMetricSampleIndexNames.swift       ← index-name reader
│       ├── readStoredSchemaVersion.swift          ← stored-version reader
│       ├── seedMetricRow.swift                    ← metric row seeder
│       ├── seedV1Database.swift                   ← seeded old stores, v1 to v6
│       ├── seedV2Database.swift
│       ├── seedV3Database.swift
│       ├── seedV4Database.swift
│       ├── seedV5Database.swift
│       └── seedV6Database.swift
└── rust/
    ├── Cargo.toml
    ├── src/
    │   ├── lib.rs
    │   ├── observer_sink_error.rs     ← what open() returns (+ observer_sink_error_impl.rs)
    │   ├── store.rs                   ← Rust StatsStore
    │   ├── store/
    │   │   ├── admission_gate.rs      ← lifecycle state + admitted calls close() waits for (§4.5)
    │   │   ├── admission.rs           ← one admitted call, released on drop
    │   │   └── …                      ← one item or impl group per file; *_tests.rs are lib tests
    │   └── sink.rs                    ← Rust PersistenceStatsSink
    ├── schema-migrations/             ← upgrade crate, not linked by the library (§5)
    │   ├── src/                       ← upgrade_stats_store.rs, stats_store_ladder.rs, apply_monitoring_step.rs, …
    │   └── tests/                     ← main.rs (unit group), integration/ (integration group)
    └── tests/
        ├── main.rs                    ← unit-group program
        ├── conformance_unit.rs
        ├── lifecycle_unit.rs
        └── integration/
            ├── main.rs                ← integration-group program
            ├── conformance.rs
            ├── lifecycle.rs
            ├── linked_sqlite_engine_tests.rs
            ├── seed_race_tests.rs
            ├── sink_tests.rs
            └── timestamp_millisecond_tests.rs
```

---

## 3. Dependencies

| Dependency | Direction | Rationale |
|---|---|---|
| `IntellectusLib` | ObserverSink depends on | Provides `StatsSink` protocol and `StatSample` datum |
| `PersistenceKit` + `PersistenceKitSQLite` | ObserverSink depends on | Provides `Storage` protocol and `SQLiteStorage` backend |
| `PersistenceKitSchemaMigrations` | the schema-migrations target depends on | Runs the storage-layout upgrade and the ladder, and takes `SchemaUpgradeAdmission` (§5) |
| `MootProductIdentity` | ObserverSink depends on (Swift only) | Provides the OSLog subsystem name |

Layering is correct and non-inverting: ObserverSink depends on the libraries
and kits below it and none of them depends back on it.

### Layer

ObserverSink is kit-layer code that sits in `packages/libs/ObserverSink/`. Its
whole job is a persisted store over PersistenceKit, so in both ports it depends
on a kit, and it counts at the kit layer, just above PersistenceKit:

- It may depend on libraries and on PersistenceKit, as it does today.
- No library depends on it. Its consumers are a kit (AriaMcpKit) and apps
  (moot-mgr, moot-bridge), all above PersistenceKit.
- Tooling's cctao layer rules (`tools/temperare/tao.toml`) check Swift
  `Package.swift` files. They count `packages/libs/ObserverSink/Package.swift`
  at the kit layer, so they do not report its PersistenceKit dependency as a
  libs-to-kits inversion. They do not check Rust crates, so the crate
  `observer-sink` is placed by this section alone.

The folder does not move: the move would change every consumer's package
paths and gain nothing in layering.

Consumers (downstream):

| Consumer | Swift | Rust | Use |
|---|---|---|---|
| `apps/moot-mgr` | yes | yes | Owns the stats store file; reads the dashboard queries; runs retention; toggles the monitoring flag |
| `packages/kits/AriaMcpKit` | yes | yes | The resident observer installs `PersistenceStatsSink` behind the recent window; serves topology snapshots |
| `apps/moot-bridge` | yes | no | `--stats-store` installs `PersistenceStatsSink` |

---

## 4. Schema

Four SQLite tables. All timestamps are stored as **TEXT (ISO-8601 UTC, millisecond
precision)**; no REAL timestamp columns exist. This is a hard schema invariant
across the substrate: date storage is always TEXT, never a Unix-epoch REAL.

### 4.1 `metric_samples`

Stores metric observations from `StatSample.metric(name:value:tags:ts:)`.

| Column | Type | Notes |
|---|---|---|
| `row_id` | UUID TEXT PK | Synthetic primary key assigned by store |
| `name` | TEXT NOT NULL | Dot-separated metric name |
| `value` | REAL NOT NULL | Measured quantity |
| `tags` | TEXT NOT NULL | JSON-encoded `[String: String]` tag map, keys sorted |
| `ts` | TEXT NOT NULL | ISO-8601 UTC (see encoding note below) |
| `dropbox_id` | TEXT NOT NULL | Identifier of the consumer that emitted the sample |

Storage is always TEXT (ISO-8601 UTC). Both ports take the sample time as
epoch seconds (`ts: Double` in Swift, `ts: f64` in Rust), exactly as
`StatSample` carries it, and convert it to the ISO-8601 string at the store
boundary before insertion. In range, both ports round to the nearest millisecond
using Swift Date and PersistenceKit codec arithmetic (ties toward positive
infinity). Golden vectors include `1700000000.123` → `2023-11-14T22:13:20.123Z`,
`1700000000.9996` → `2023-11-14T22:13:21.000Z`, `-0.0004` →
`1970-01-01T00:00:00.000Z`, `0.0625` → `1970-01-01T00:00:00.063Z`,
`253402300799.9996` → `9999-12-31T23:59:59.999Z`, and `-15000000000.123`
→ `1494-09-01T21:19:59.877Z`. Aggregate `last_metric_ts` returns the stored
timestamp text. `retention_cutoff` uses Swift's PersistenceKit codec or Rust's
`epoch_to_iso8601` and follows the same per-port encoding and clamp rules.
Both ports constrain the encoded year to 0001–9999
so a NaN, infinite or out-of-range value cannot produce a malformed year.
Swift uses PersistenceKit's ISO-8601 encoder, which clamps input above the
upper bound to `9999-12-31T23:59:59.999Z`. Rust's `epoch_to_iso8601` clamps
whole seconds to `9999-12-31T23:59:59Z` but retains the input's fractional
second (for example, `.000Z` or `.500Z`). Retention removes the entire
clamp-ceiling second in both ports (§7), not only one of these strings.
There is never a REAL timestamp column (invariant I-1).

The tag map is encoded as a flat JSON object. The stored bytes are the
contract, and both ports write the same bytes (R-87): keys in bytewise UTF-8
order, `/` not escaped, no whitespace, and the `serde_json` escape set for
control characters. Rust uses `serde_json` over a `BTreeMap`. Swift builds the
text by hand (`encodeTagsJSON`), because `JSONSerialization` escapes `/` and
`.sortedKeys` does not sort by bytes. An empty map is stored as `{}`. A map
decoded by either port is equal to the map that was written. Rows written by
the older Swift form (case-insensitive, numeric-aware key order, `/` escaped as
`\/`) need no migration, because both ports decode either form to the same
map (vector D1). Both ports test the byte form against the shared golden
vectors V1-V6.

Indices on `metric_samples`:

- `idx_metric_samples_ts` on `(ts)`: retention delete performance.
- `idx_metric_samples_dropbox_name_ts` on `(dropbox_id, name, ts)` (v5):
  per-dropbox counts and the per-(dropbox, name) latest-row probe.
- `idx_metric_samples_name_ts` on `(name, ts)` (v6): name-only metric queries
  (a name filter with no dropbox), which the composite cannot seek because it
  leads with `dropbox_id`.

`event_samples` carries `idx_event_samples_ts` on `(ts)`.

### 4.2 `event_samples`

Stores topology events from `StatSample.event(kind:nounType:rowID:estate:ts:)`.

| Column | Type | Notes |
|---|---|---|
| `row_id` | UUID TEXT PK | Synthetic primary key |
| `kind` | TEXT NOT NULL | EventKind raw string: `"capture"` or `"think"` |
| `noun_type` | INTEGER NOT NULL | NounType ordinal from SubstrateTypes |
| `estate_row_id` | TEXT NOT NULL | The substrate entity's row UUID string |
| `estate` | TEXT NOT NULL | Estate identifier string |
| `ts` | TEXT NOT NULL | ISO-8601 UTC |
| `dropbox_id` | TEXT NOT NULL | Consumer dropbox identifier |

Column named `estate_row_id` (not `row_id`) to avoid collision with the
synthetic primary key.

Index: `idx_event_samples_ts` on `ts`.

### 4.3 `control`

Key-value pairs for global state. Primary key is `key` (upsert semantics).

| Column | Type | Notes |
|---|---|---|
| `key` | TEXT NOT NULL PK | Control key |
| `value` | TEXT NOT NULL | Control value |

Well-known rows:

| Key | Value | Semantics |
|---|---|---|
| `"monitoring"` | `"1"` / `"0"` | Global monitoring on/off flag (manager writes, sink reads). Defaults to `"1"` (ON) for new stores (monitoring-default behavior). |
| `"monitoring_source"` | `"default"` / `"user"` / `"unknown"` | Records the origin of the current monitoring value. `"default"` = system-seeded; `"user"` = explicitly set via `setMonitoringEnabled`; `"unknown"` = ambiguous opt-out that predates the monitoring-default migration, preserved without change. The monitoring-default migration uses this to distinguish seed values from explicit user choices. |
| `"retention_cutoff"` | ISO-8601 TEXT | Cutoff timestamp of the last retention pass. Defaults to epoch zero (`"1970-01-01T00:00:00.000Z"`) to indicate no pass has run. |

`StatsStore.open()` uses seed-if-absent semantics, never upsert-on-open, so an
existing value (e.g. an operator-set monitoring flag) is preserved across
re-opens. More than one process opens the same store (moot-mgr, the resident
daemon, moot-bridge), so each seed is atomic: one insert-if-absent statement,
or the existence check and insert in one transaction. A second opener that
loses the race keeps the existing row and does not fail (R-87):

- `monitoring` is seeded `"1"` when absent.
- `monitoring_source` is seeded `"default"` when `monitoring` was seeded in the
  same open (a fresh store). On an existing store, the monitoring-default step
  (§6, hop 6 → 7, run only by the upgrade routine) writes it. Both ports.
- `retention_cutoff` is seeded with epoch zero when absent.

The lifecycle that makes `open()` the only place the schema is declared, and
what every other call does before it, is §4.5.

### 4.4 `topology_snapshots` (v2)

Added by the v1→v2 migration. Stores the latest governor-computed topology payload
for each estate. One row per estate; the autonomic governor upserts after each
topology-recompute duty cycle.

| Column | Type | Notes |
|---|---|---|
| `estate` | TEXT NOT NULL PK | Estate identifier (PRIMARY KEY; one row per estate, latest-wins upsert) |
| `generated_at` | TEXT NOT NULL | ISO-8601 UTC timestamp of when the governor produced the snapshot |
| `payload` | TEXT NOT NULL | JSON-encoded ARIAGraphPayload bytes; served verbatim by `/api/graph` and moot-mgr |
| `topology_fingerprint` | TEXT NULL | Stable topology-inputs fingerprint (FNV-1a, process-independent). Added by v2→v3 migration. Nullable: pre-v3 rows and snapshots written without a fingerprint store NULL. |

A nil-estate read selects the greatest `generated_at` instant across estates;
on equal instants it selects the smallest estate in bytewise UTF-8 order. A
row without a text estate ranks below one with a text estate on a tie.

The fingerprint lets a restarting governor compare the persisted inputs fingerprint against
freshly-computed inputs and skip the full drawer/tunnel/fact read when they match.

The payload must be UTF-8. The Swift writer throws `StorageError.invalidQuery`
on a payload that is not valid UTF-8; the Rust writer takes `&str`, and its
bytes variant converts invalid UTF-8 lossily (U+FFFD).

### 4.5 Store lifecycle

Each `StatsStore` instance has three states, the same in both ports:
`created` → `opened` → `closed`. `closed` is terminal.

- **`created`**: the state after `init(url:)` / `new(path)`. It means
  `open()` has not yet succeeded on this instance, so every public I/O method
  refuses (the not-open refusal, below). It does not mean storage is
  untouched: construction already opens the SQLite connection, creating the
  database file if it is absent, and a failed `open()` leaves the store
  `created` even after it has declared the schema or seeded some control rows
  on storage. What those completed steps wrote stays, and a retry runs the
  same idempotent open.
- **`opened`**: reached when `open()` succeeds. `open()` declares the schema
  on the store's own storage instance (S-205 item 5) and seeds the control rows
  (§4.3). On a new store it creates the tables at the current version; on a
  store at the current version it creates nothing. A store whose ObserverSink
  version is below current is refused with `ObserverSinkError.migrationRequired(stored:required:)`
  / `ObserverSinkError::MigrationRequired { stored, required }` (PersistenceKit's
  below-version refusal mapped by case, never by text), and nothing is written;
  `mootx01 upgrade` brings it to current (§5). `open()` runs no hop and no
  monitoring-default step (ADR 0203, ADR 0205). It is the only point where the
  schema is declared: no read or write declares it on its own.
  Status: until PersistenceKit's typed below-version refusal reaches a store
  below the current storage layout, `open()` reads
  `schemaLedgerVersion(for: "ObserverSink")` /
  `schema_ledger_version_for("ObserverSink")` before it declares the schema and
  refuses a stored version from 1 through 6 itself with the same
  `migrationRequired`, so an empty ladder can never stamp a version-6 store 7
  (ADR 0206). The read goes when PersistenceKit's refusal reaches such stores,
  and the mapping by case above is then the only check.
  - A failed `open()` leaves the state unchanged, so a `created` store may
    retry it.
  - `open()` on an opened store runs the same idempotent open again
    (seed-if-absent, so an operator-set flag survives).
  - If `close()` runs while `open()` is in flight, `closed` wins: the store
    does not become `opened`.
- **`closed`**: set by `close()` from any state. `close()` then waits until
  every call already admitted (`open()` and every public I/O method are
  admitted for their whole body) has returned, and only then closes the
  storage: a call either completes or is refused, and none meets a closed
  storage. `close()` is idempotent; concurrent calls all wait. It must not be
  called from inside a call on the same store, which it would wait on. `open()`
  on a closed store refuses without touching storage; a closed store cannot be
  reopened, so a caller that needs the store again constructs a new instance.

**The not-open refusal.** Every public I/O method checks the state first,
before any argument validation or I/O, and refuses unless the store is
`opened`. The methods are: the monitoring flag read and write, metric and
event inserts, the topology snapshot write (Rust: both the `&str` and the
bytes variant), the topology snapshot and fingerprint reads, every metric and
event query, the metric count, the per-dropbox aggregates, both retention
deletes, and `storageStats` / `storage_stats`. The refusal is an existing
PersistenceKit error case with a fixed reason:

- Swift: `StorageError.backendUnavailable(reason: StatsStore.notOpenReason)`
- Rust: `StorageError::BackendUnavailable { reason }` with
  `reason == StatsStore::NOT_OPEN_REASON`

The reason text is byte-identical in both ports:

```
StatsStore is not open: call open() before any read or write; a closed store cannot be reopened
```

`StatsStore.isNotOpenRefusal(_:)` / `StatsStore::is_not_open_refusal`
returns true only for `backendUnavailable` with exactly that reason, whether it
comes bare or wrapped as `ObserverSinkError.storage` / `ObserverSinkError::Storage`
(the form `open()` returns). Any other `backendUnavailable` reason, any other case
(and, in Swift, any other error type) gives false: a real backend fault must never
read as a closed store. Rust offers one call that a caller holding either error type
can make (ADR 0289).

The state belongs to the instance, not to the file. An instance that was never
opened is refused even when another instance or process has already created
the tables in the same file. A refused write writes nothing.

Every opener (moot-mgr, the resident daemon, moot-bridge, in both ports)
calls `open()`, which creates a new store and refuses an older one; an opener
meets `migrationRequired` on every store below current until `mootx01 upgrade`
has run (moot-mgr `MootManager+Lifecycle.swift` / `moot_manager_lifecycle.rs`,
moot-bridge `installStatsStore.swift`). PersistenceKit's `openExisting` /
`open_existing` is not part of this lifecycle.

---

## 5. Schema version

`StatsStore.schemaVersion = 7` (Swift) / `StatsStore::SCHEMA_VERSION = 7` (Rust).

Schema version is stored in PersistenceKit's internal `_storagekit_migrations` table,
keyed by `kit_id = "ObserverSink"`: that ledger row is the stats store's version
stamp. Future schema changes require a `Migration` entry in the
schema-migrations target's ladder declaration, and the declared migration ladder must end at the declared
version (gated in both ports). The hops live in ObserverSink's schema-migrations
target (Swift `ObserverSinkSchemaMigrations`, Rust
`packages/libs/ObserverSink/rust/schema-migrations/`), which the library does not
link. Its one public upgrade routine takes PersistenceKit's
`SchemaUpgradeAdmission` (PERSISTENCEKIT_SPEC I-7) and runs PersistenceKit's
ladder runner over the declaration; `mootx01 upgrade` calls it for the stats
store. Each hop is gated on the stored version, so a current store runs none.
The routine runs hop 6 → 7 inside one PersistenceKit `transaction(_:)` /
`transaction(isolation, block)` on the stats store: the monitoring-default step
(§6) and then the ladder runner, whose hop joins the routine's bracket as a
SAVEPOINT (PERSISTENCEKIT_SPEC I-7, one transaction per hop and a `migrate`
inside a caller's transaction). The step's write and stamp 7 commit together or
not at all. PersistenceKit's `Migration` carries no data operation and gains
none (ADR 0206).

Version history:

- **v1**: Initial schema, `metric_samples`, `event_samples`, `control`.
- **v2**: Added `topology_snapshots` table (one row per estate, latest-wins upsert;
  `estate`, `generated_at`, `payload`).
- **v3**: Added `topology_snapshots.topology_fingerprint` nullable column so the
  autonomic governor can skip the full topology read on restart when inputs are unchanged.
- **v4**: Added `idx_metric_samples_dropbox_id` index on `metric_samples.dropbox_id`
  for per-dropbox COUNT(*) queries.
- **v5**: Replaced `idx_metric_samples_dropbox_id` with composite index
  `idx_metric_samples_dropbox_name_ts` on `(dropbox_id, name, ts)`, ascending.
  Its equality columns and ordering column match the per-(dropbox, name) probes
  used by `queryLatestMetricsByNamesAndDropboxes`.
- **v6**: Added `idx_metric_samples_name_ts` on `(name, ts)`. A name-only query
  (name filter, no dropbox) has an index with name as its leading column; the
  v6 EXPLAIN test checks that its plan mentions `idx_metric_samples_name_ts`.
- **v7**: The monitoring-default step (§6) as hop 6 → 7. CE v1.1.7 ran the same
  step inside `open()` without a stamp, so a store at 6 may already hold its
  result; the step's arm table (§6) is a function of the two control rows and
  changes nothing on a store it has already run on, so the hop takes either
  store to 7 without a probe.

Both ports replay the v4→v5 `dropIndex`: a migrated store loses
`idx_metric_samples_dropbox_id` and a fresh store never has it.

---

## 6. Monitoring on/off signal

The global monitoring flag is a row in the `control` table (`key = "monitoring"`).

- **Default**: `"1"` (ON) for new stores, seeded by `StatsStore.open()` (monitoring-default
  behavior).
- **Monitoring-default migration** (hop 6 → 7, run by the upgrade routine on
  an existing store, §5; never by `open()`):
  - `monitoring = "0"` and `monitoring_source = "default"`: the value was
    system-seeded by a binary that predates default-ON seeding, so it is flipped to `"1"`.
  - `monitoring = "0"` and no `monitoring_source` row: an explicit opt-out
    cannot be told apart from the old default, so `"0"` is preserved and
    `monitoring_source` is set to `"unknown"`; later opens leave it alone.
  - no `monitoring_source` row and `monitoring` is anything other than `"0"`
    (in practice `"1"`): `monitoring_source` is set to `"default"`.
  - `monitoring_source = "user"` or `"unknown"`: never changed.

  The migration reads both rows and makes at most one write, inside the
  upgrade routine's one transaction (§5), which PersistenceKit opens with
  `BEGIN IMMEDIATE` on SQLite, so another handle's write lands before the
  read or after the commit, never between them.
- **Manager writes** `monitoring_source = "user"` first, then sets the flag to
  `"1"` when enabling monitoring or `"0"` when disabling it. The upgrade
  routine's monitoring step, running before, between or after these writes, never
  overwrites the setter's value: before, the setter's writes land after it; otherwise it reads
  source `"user"` and changes nothing.
- **`PersistenceStatsSink`** reads this row on every `receive(_:)` call (Swift:
  unless the in-flight cap, §8, drops the sample first). If the
  value is not `"1"`, or the row is absent, or the read fails, no sample row is
  written. The flag read itself is a store read (a primary-key lookup on a tiny
  table) on every sample. A store that is not open (§4.5) refuses the read, so
  the sample is dropped; §8 states how the sink reports that.

This **flag-row signal mechanism** lets monitoring be toggled centrally: the
flag lives in durable storage, so any consumer that reads it on each
`receive(_:)` call observes the current state without coordination.

Note: `Intellectus.isEnabled` (IntellectusLib level) provides a first short-circuit
gate that prevents `receive(_:)` from being called at all when monitoring is
disabled at the IntellectusLib level. The store flag provides a second layer:
the manager can turn off the store flag without requiring every consumer to be
restarted.

---

## 7. Retention

Retention removes rows older than a caller-supplied cutoff and all rows in
the timestamp clamp's ceiling second, regardless of the cutoff. No `Date()`
is ever called inside any engine: determinism is required.

- `StatsStore.deleteMetricsBefore(cutoff: Date, now: Date) -> Int`
- `StatsStore.deleteEventsBefore(cutoff: Date, now: Date) -> Int`

For the corresponding table, each deletes rows matching either arm of this
predicate on the stored ISO-8601 TEXT:

```text
ts < cutoff OR ts >= "9999-12-31T23:59:59.000Z"
```

The return value counts all rows deleted, including ceiling-second rows. A
row at `9999-12-31T23:59:58.xxxZ` is kept unless it is strictly before
`cutoff`. The ceiling-second floor is defined once per port:
`StatsStore.retentionCeilingSecondFloor` in Swift is epoch second
`253_402_300_799`; Rust's `retention_ceiling_second_floor()` formats that
same second from `MAX_EPOCH_SECS`.

The ceiling arm removes rows clamped into year 9999, including timestamps
produced by interpreting epoch milliseconds as seconds. Such rows can remain
under `ts < cutoff` alone. Matching the entire second, rather than one ceiling
string, makes
both ports remove the same rows: Swift's PersistenceKit encoder writes
`.999Z` for upper-out-of-range input, while Rust retains the input fraction
when clamping whole seconds (for example, `.000Z` or `.500Z`; §4.1).

The manager calls these on its retention schedule, passing a cutoff computed
from its own clock and retention window. After deletion, the
`"retention_cutoff"` control row is still updated with the ISO-8601 string of
`cutoff`, not the ceiling-second floor. `now` is accepted for the determinism
convention but is not read or recorded.

Rust equivalents:
- `StatsStore::delete_metrics_before(cutoff_epoch_secs: f64, now_epoch_secs: f64)`
- `StatsStore::delete_events_before(cutoff_epoch_secs: f64, now_epoch_secs: f64)`

---

## 8. `PersistenceStatsSink`: sink design

| Property | Value |
|---|---|
| Protocol | `StatsSink` (IntellectusLib) |
| State | Holds a `StatsStore` reference and a `dropboxID` string. The `dropboxID` is the stable identifier of the consumer feeding this sink; every row it writes is stamped with it so samples from multiple consumers sharing one store can be distinguished. |
| `receive(_:)` | Synchronous entry. Swift: in-flight cap check, then a Task that reads the store flag and inserts. Rust: reads the store flag and inserts inline |

### Swift port

`receive(_:)` is synchronous and non-blocking. Each sample is dispatched to an
unstructured `Task` for async store I/O (required because `SQLiteStorage` is
actor-isolated). Inside the Task the monitoring flag is read first. Errors from
the `Task` are logged at `.error` level (OSLog) as the error handling below
states; never thrown. A discard because monitoring is off is logged at
`.debug`.

**In-flight cap (backpressure, issue #48)**: before dispatching a Task, the
Swift port checks an `InFlightCounter` capped at 64. If the cap is already
reached, `receive(_:)` returns immediately and the sample is silently dropped:
no log is emitted and no error is reported. This bounds Task backlog and memory
growth under sustained high-rate emission. 64 concurrent inserts is generous for
any realistic workload. Telemetry loss under extreme backpressure is acceptable
for the stats-recording use case.

### Rust port

`receive` is fully synchronous (the `StatsSink` trait is synchronous; `SqliteStorage`
is mutex-backed synchronous I/O). No thread spawning. Errors are printed to `stderr`,
best effort, as the error handling below states. The Rust leg has no in-flight cap because
there are no Tasks to bound.

This is intentional: Rust and Swift have different concurrency models. The core
behavior is the same on both legs: gate on the monitoring flag → insert if on →
discard if off → never panic. Swift additionally gates on the in-flight cap before
dispatching a Task; the Rust leg goes directly to the flag check.

### Error handling (both ports)

The sink sorts a store error from the flag read or the insert into one of two
classes. Neither is thrown or panicked (I-3), and in both the sample is
dropped.

- **Not-open refusal** (`StatsStore.isNotOpenRefusal(_:)` /
  `StatsStore::is_not_open_refusal` is true, §4.5). The sink counts every
  refused sample and logs one error line per condition. A condition starts
  with the first refusal after the sink is constructed, or after the last
  successful flag read; later refusals in the same condition log nothing. A
  successful flag read ends the condition, so the next refusal logs again. The
  line, the same in both ports:

  ```
  PersistenceStatsSink: StatsStore refused the sample: not open; samples are dropped until the store is opened
  ```

- **Any other error** (transient I/O and the like). One line per sample,
  labelled by the step that failed:
  - flag read: `PersistenceStatsSink: monitoring flag read failed: <error>`
  - insert: `PersistenceStatsSink: store write failed: <error>`

Logging is best effort and cannot break I-3. Swift logs through OSLog, whose
calls do not throw. Rust writes each line, followed by a newline, to `stderr`
and drops a failed write (for example EPIPE when `stderr` is a pipe whose
reader has exited): the line is lost, the sink does not panic, and the counts
and the once-per-condition latch are unchanged.

The refusal count and the count of refusal log lines are for tests only.
Swift reads them through `@testable`. Rust reads them through `pub` accessors
compiled only in this crate's test builds or with its opt-in `test-seams`
feature, which the crate's own test runner turns on for every test run of the
crate, and which no default or dependent build enables. They are tested in
`tests/integration/sink_tests.rs` and are not a supported API.

---

## 9. Conformance tests

Both ports ship conformance tests; Rust also has engine-linkage tests:

- Swift: 82 Swift Testing tests in two targets. The unit target
  `Tests/ObserverSinkTests` holds `ObserverSinkConformanceUnitTests.swift` (1),
  `MonitoringMigrationArmTests.swift` (1), `SchemaLadderEndTests.swift` (1),
  `StatsStoreAdmissionGateTests.swift` (2) and `StatsStoreLifecycleUnitTests.swift` (2):
  7 tests in 5 suites. The integration target
  `Tests/Integration/ObserverSinkIntegrationTests` holds
  `ObserverSinkConformanceTests.swift` (40), `SeedRaceAndTagBytesTests.swift` (10),
  `StatsStoreLifecycleTests.swift` (6), `StatsStoreUpgradeTests.swift` (7 test
  functions, 22 argument rows) and `TimestampMillisecondTests.swift` (12):
  75 tests in 6 suites.
- Rust: 108 tests in all (plus 1 ignored doc-test). The unit run holds 15: 9 in
  the library under `src/store/` (7 `epoch_iso_tests`, 2 in
  `admission_gate_tests.rs`), 3 in the unit-group program `tests/main.rs`
  (`conformance_unit.rs` 1, `lifecycle_unit.rs` 2) and 3 in
  `rust/schema-migrations/` (`monitoring_migration_arm_tests.rs` 1,
  `stats_store_ladder_tests.rs` 1, `tests/main.rs` 1). The integration run
  (`GROUP=integration`) holds 93. The program `tests/integration/main.rs` holds
  `conformance.rs` (46 tests), `lifecycle.rs` (6),
  `linked_sqlite_engine_tests.rs` (2), `seed_race_tests.rs` (3),
  `sink_tests.rs` (3) and `timestamp_millisecond_tests.rs` (12): 72 tests. It is
  built only with the non-default `test-seams` feature, which compiles the
  seed-race hook setter and the sink's refusal counters it reads. The program
  `rust/schema-migrations/tests/integration/main.rs` holds
  `upgrade_stats_store_tests.rs` (21). The engine-linkage tests assert
  SQLite version 3.53.1 and a SQLCipher version string starting with `4.16.0`.

Tests cover:
1. Schema version constant correct, and the migration ladder ends at it
2. Control rows seeded on open (monitoring defaults ON); re-open
   preserves a set flag; a flag turned off with `setMonitoringEnabled` stays
   off across a re-open (the `monitoring_source` value itself is not
   asserted there); the monitoring-default step is the upgrade routine's (item 21)
3. Monitoring flag write-read round-trip; an explicit `setMonitoringEnabled`
   write of either `false` or `true` records `monitoring_source = "user"`
   (fresh stores start with `"default"`), tested in both ports by same-named
   tests: Swift `setMonitoringEnabledRecordsUserSource` and Rust
   `set_monitoring_enabled_records_user_source`
4. Metric emit → stored → readback (name, value, tags, ts, dropboxID match)
5. Event emit → stored → readback (kind, nounType, rowID, estate, ts match)
6. Monitoring off → sink discards samples
7. `deleteMetricsBefore` rolls off old rows, keeps new rows
8. `deleteEventsBefore` rolls off old event rows, keeps new rows
9. Tag map JSON round-trip (3-entry map) and empty tag map round-trip
10. Topology snapshots: write/read, latest-wins upsert, nil estate selects the
    newest; ties select the smallest estate by UTF-8 bytes. The twin tests
    `topologySnapshotNilEstateTieSmallestEstateWrittenFirst`,
    `topologySnapshotNilEstateTieSmallestEstateWrittenLast`, and
    `topologySnapshotNilEstateTieOrdersEstatesByUtf8Bytes` have Rust twins
    `topology_snapshot_nil_estate_tie_smallest_estate_written_first`,
    `topology_snapshot_nil_estate_tie_smallest_estate_written_last`, and
    `topology_snapshot_nil_estate_tie_orders_estates_by_utf8_bytes`. Unknown
    estate returns nil; fingerprint round-trip and null
11. Latest-per-pair and per-dropbox aggregate queries, the `limit` clamp
    to 8192, name-set filtering, the empty name set, the direct dropbox
    filter on `queryMetricsByNames` and `countMetrics` (both ports)
12. Seeded v3, v4 and v5 stores migrate to v7 with the expected index set. A
    stored v1 through v6 store is refused by `open()` with
    `migrationRequired(stored:, required: 7)` and left byte-identical, one case
    per version in both ports. A separate v6 EXPLAIN check confirms the name-only
    metric query uses `idx_metric_samples_name_ts`.
13. `storageStats` reports the store's own SQLite health
14. Rust only: epoch-to-ISO-8601 clamping for extreme, NaN and infinite input
15. Seed-race cases R1-R3: a seed that loses the race keeps the winner's row
    and `open()` does not throw (§4.3)
16. Tag JSON byte form: golden vectors V1-V6 and the older-form decode D1,
    in both ports (§4.1)
17. Ceiling-second retention (§7): Swift `retentionRemovesCeilingMetrics` /
    `retentionRemovesCeilingEvents` and Rust `retention_removes_ceiling_metrics` /
    `retention_removes_ceiling_events`. Each inserts six rows: two
    out-of-range timestamps (whole and fractional), the exact ceiling-second
    floor, one second below the ceiling, a normal old row and a normal new
    row. Retention returns 4, removing the three ceiling rows and the old row,
    while preserving the below-ceiling and normal new rows.
18. Store lifecycle and the not-open refusal (§4.5, §8), same-named in both
    ports except the close case below (Swift `StatsStoreLifecycleTests.swift` in the integration target
    and, for the predicate, `StatsStoreLifecycleUnitTests.swift`; Rust
    `tests/integration/lifecycle.rs`, for the predicate
    `tests/lifecycle_unit.rs`, and for the sink `tests/integration/sink_tests.rs`):
    - `everyPublicIoMethodRefusesBeforeOpen` /
      `every_public_io_method_refuses_before_open`: every public I/O method
      of a store that was never opened refuses (the flag read refuses rather
      than returning false); after `open()` the metric count is 0.
    - `unopenedInstanceOnExistingStoreIsRefused` /
      `unopened_instance_on_existing_store_is_refused`: a second, unopened
      instance on a file another instance opened and wrote to is refused.
    - `doubleOpenIsIdempotent` / `double_open_is_idempotent`: a second
      `open()` succeeds and keeps a flag set to off.
    - `closedStoreRefusesIoAndReopen` / `closed_store_refuses_io_and_reopen`:
      after `close()`, I/O and `open()` refuse; a second `close()` succeeds.
    - `notOpenRefusalIsIdentified` / `not_open_refusal_is_identified`: the
      predicate is true for the refusal and false for `backendUnavailable`
      with another reason and for another case.
    - `sinkSurfacesNotOpenRefusalOnce` / `sink_surfaces_not_open_refusal_once`:
      a sink over an unopened store drops three samples without throwing or
      panicking, counts three refusals and logs one line; after `open()` a
      sample is stored; after `close()` the next refusal logs a second line.
    - Swift `closeWaitsForInFlightCalls` / Rust
      `close_with_concurrent_calls_allows_completion_or_refusal`: workers
      call I/O methods in a loop while `close()` runs; each call completes or
      gets the not-open refusal, and a call after `close()` returns is refused.
19. Rust only: the sink's logging on a broken `stderr` (§8, I-3), in
    `tests/integration/sink_tests.rs`. `sink_logging_never_panics_on_broken_stderr` runs
    `broken_stderr_child` three times, each in a fresh process of the same
    test program whose `stderr` is a pipe with no reader, once per log line:
    the not-open refusal (two refused samples, two refusals, one line), the
    flag-read failure and the store-write failure (each made by dropping the
    table through a second connection). Each child must pass with no panic and
    unchanged counts. The child test does nothing in an ordinary run. Swift has
    no counterpart: OSLog has no `stderr` write to fail.

20. Millisecond timestamp twins (`TimestampMillisecondTests.swift` and
    `tests/integration/timestamp_millisecond_tests.rs`) check metric, event, topology,
    retention cutoff and aggregate text, rounding vectors and retention boundary.

21. The upgrade routine (§5, §6), in Swift `StatsStoreUpgradeTests.swift` and
    Rust `rust/schema-migrations/tests/integration/upgrade_stats_store_tests.rs`.
    Every arm of §6 and every pair that selects no arm, eight cases (Swift
    `upgradeMonitoringArms`, Rust `upgrade_monitoring_arms_*`); a current store
    is left byte-identical (`currentStoreUpgradeLeavesFileUnchanged` /
    `current_store_upgrade_leaves_file_unchanged_*`); re-opening a current store
    changes nothing (Swift `reopeningCurrentStoreDoesNotRunMonitoringMigration`);
    a refused version stamp rolls back the monitoring step
    (`upgradeStampFailureRollsBackMonitoringStep` /
    `upgrade_stamp_failure_rolls_back_monitoring_step`); a call without admission
    is refused and leaves the file unchanged
    (`upgradeWithoutAdmissionRefusesWithoutChangingFile` /
    `upgrade_without_admission_refuses_without_changing_file`). The arm table is
    also unit-tested (`MonitoringMigrationArmTests.swift`,
    `rust/schema-migrations/src/monitoring_migration_arm_tests.rs`).

---

## 10. Invariants

- **I-1**: All `ts` columns are TEXT (ISO-8601 UTC). No REAL timestamp columns.
- **I-2**: No `Date()` / `SystemTime::now()` call inside any engine method.
  All time values are caller-supplied.
- **I-3**: `receive(_:)` must never throw or panic. Store errors are logged,
  not propagated: a not-open refusal once per condition, any other error once
  per sample (§8). A failed log write is dropped, never panicked.
- **I-4**: Both Swift and Rust ports must pass their conformance tests before
  either can be merged.
- **I-5**: The `estate_row_id` column name is stable, renaming would break
  existing databases. This is a schema invariant.

---

## 11. Future evolution

- **Recent window (shipped)**: The bounded in-process recent window is provided
  by IntellectusLib's `RecentWindowSink`, which the resident observer
  (AriaMcpKit) installs as the global sink and configures to *forward* each
  sample to `PersistenceStatsSink`. So one installed sink both retains a bounded
  recent window (liveness proof) and persists durably. `RecentWindowSink` takes
  its capacity at construction; the resident observer's default is 256 samples.
- **Batch-flush (anticipated)**: Batch-flush in `PersistenceStatsSink`. If
  benchmarks show per-sample Task overhead is measurable, a 100-sample batch on
  a 1-second timer would reduce SQLite write amplification.
- **Postgres backend**: `StatsStore` will gain a Postgres variant when
  multi-host aggregation is required. The `SchemaDeclaration` already describes
  the tables portably; only the `EstateConfiguration.backend` changes.

---
