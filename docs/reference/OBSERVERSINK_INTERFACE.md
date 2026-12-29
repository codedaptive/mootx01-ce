---
title: ObserverSink Interface
version: 4.0.0
status: active
description: The public Swift and Rust API surface of ObserverSink, with the cross-port concordance.
spec_type: kit
authors: MOOTx01 maintainers
date: 2026-12-28
relates_to:
  - docs/reference/OBSERVERSINK_SPEC.md
  - docs/reference/PERSISTENCEKIT_SPEC.md
---

# ObserverSink Interface

The public API surface of `ObserverSink`.

---

## Swift

### `StatsStore`

```swift
public final class StatsStore: Sendable {

    // MARK: - Schema

    /// Schema version 7. open() refuses an older store with migrationRequired; mootx01 upgrade runs the hops (SPEC §4.5, §5).
    public static let schemaVersion: Int

    /// PersistenceKit SchemaDeclaration: four tables (metric_samples, event_samples,
    /// control, topology_snapshots) and four indices, with no upgrade steps: the
    /// migration ladder is in ObserverSinkSchemaMigrations.
    public static let schema: SchemaDeclaration

    // MARK: - Lifecycle

    /// Create a StatsStore backed by SQLite at `url`, in the `created` state
    /// (SPEC §4.5). Call `open()` before I/O: until `open()` succeeds on this
    /// instance, every public I/O method throws the not-open refusal, even if
    /// the file already holds the tables.
    public init(url: URL) throws

    /// Open the store: declare the schema on this store's own storage instance
    /// (the only declaration point) and seed default control rows
    /// (seed-if-absent: an operator-set flag survives re-open). It runs no
    /// migration and no monitoring-default step. A store whose ledger version is
    /// below `schemaVersion` is refused and nothing is written (SPEC §4.5). On
    /// success the store is `opened`. Idempotent on an opened store; a failed
    /// open leaves the state unchanged, so it may be retried. A `close()` that
    /// starts while `open()` runs waits for it, and the store ends `closed`.
    /// - Throws: `ObserverSinkError.migrationRequired` on an older store;
    ///   `ObserverSinkError.storage` for every other failure, including the
    ///   not-open refusal on a closed store, which does not touch storage.
    public func open() async throws

    /// Close the store. Sets the `closed` state (terminal) from any state, so
    /// every new I/O call and `open()` throws the not-open refusal; then waits
    /// until every call already admitted has returned, then closes the
    /// storage. Idempotent; concurrent calls all wait. Never call it from
    /// inside a call on the same store: it would wait on that call.
    public func close() async

    // MARK: - Not-open refusal

    /// The reason carried by the not-open refusal,
    /// `StorageError.backendUnavailable(reason: notOpenReason)`, thrown by every
    /// public I/O method before a successful `open()` and after `close()`, and
    /// by `open()` after `close()`. Byte-identical to Rust's
    /// `StatsStore::NOT_OPEN_REASON`:
    /// "StatsStore is not open: call open() before any read or write; a closed store cannot be reopened"
    public static let notOpenReason: String

    /// True only for `StorageError.backendUnavailable` whose reason is exactly
    /// `notOpenReason`, bare or wrapped as `ObserverSinkError.storage` (ADR 0289);
    /// any other reason, any other case and any other error type give false.
    public static func isNotOpenRefusal(_ error: any Error) -> Bool

    // MARK: - Monitoring flag

    /// Read the global monitoring flag from the control table.
    /// Returns true iff the "monitoring" row has value "1".
    public func isMonitoringEnabled() async throws -> Bool

    /// Set the global monitoring flag (manager calls this). Writes source "user"
    /// before the flag. The upgrade routine's monitoring step runs in one
    /// `BEGIN IMMEDIATE` transaction, so it never overwrites this write (SPEC §6).
    public func setMonitoringEnabled(_ enabled: Bool) async throws

    // MARK: - Write

    /// Insert one metric sample.
    /// ts is epoch seconds (Double); stored as ISO-8601 TEXT.
    public func insertMetric(
        name: String,
        value: Double,
        tags: [String: String],
        ts: Double,
        dropboxID: String
    ) async throws

    /// Insert one topology event.
    /// kind is the EventKind raw string ("capture" or "think").
    public func insertEvent(
        kind: String,
        nounType: Int,
        rowID: String,
        estate: String,
        ts: Double,
        dropboxID: String
    ) async throws

    // MARK: - Read

    /// Query metric samples, optionally filtered by dropbox. Ordered by ts ascending.
    public func queryMetrics(dropboxID: String? = nil) async throws -> [MetricRow]

    /// Hard cap applied to any supplied `limit` in queryMetricsByNames.
    /// Mirrors Rust `MAX_METRIC_ROWS_PER_NAMED_QUERY`.
    public static let maxMetricRowsPerNamedQuery: Int  // 8192

    /// Query metric samples whose name is in `names` via SQL `WHERE name IN (...)`.
    /// Returns [] for empty `names` after the not-open check.
    /// When `limit` is nil, ordered by ts ascending (full history).
    /// When `limit` is non-nil, ordered by ts descending (most-recent first,
    /// capped); the effective limit is clamped two-sided — negatives floor to
    /// 0 (SQLite treats LIMIT -1 as unbounded), oversized values clamp to
    /// `maxMetricRowsPerNamedQuery` — so no caller value can drive unbounded
    /// work. (Rust needs no lower clamp: `usize` cannot be negative.)
    /// Use in hot read-API paths instead of queryMetrics + Swift-side filter.
    public func queryMetricsByNames(
        _ names: Set<String>,
        dropboxID: String? = nil,
        limit: Int? = nil
    ) async throws -> [MetricRow]

    /// Return the single most-recent MetricRow for each (name, dropboxID) pair.
    /// Pairs with no matching rows are skipped.
    /// Issues one `WHERE name=? AND dropbox_id=? ORDER BY ts DESC LIMIT 1` indexed
    /// query per pair — O(log n) per pair regardless of total table size.
    public func queryLatestMetricsByNamesAndDropboxes(
        _ names: Set<String>,
        dropboxIDs: [String]
    ) async throws -> [MetricRow]

    /// Return per-dropbox aggregate (count + last ts ISO-8601) for the given IDs.
    /// A dropbox with zero rows is still returned (metricCount=0, lastMetricTs=nil).
    /// Uses COUNT(*) and a single-row ts-DESC LIMIT 1 probe — no full-table decode.
    public func queryMetricAggregatesByDropbox(
        forDropboxIDs dropboxIDs: [String]
    ) async throws -> [StatsStore.DropboxMetricAggregate]

    /// Count total metric rows without decoding row content.
    /// Delegates to RowStore.count(table:where:) — SQL COUNT(*).
    public func countMetrics() async throws -> Int

    /// Query event samples, optionally filtered by dropbox. Ordered by ts ascending.
    public func queryEvents(dropboxID: String? = nil) async throws -> [EventRow]

    // MARK: - Topology snapshot (v2)

    /// Write or replace the topology snapshot for `estate`.
    /// Uses `estate` as the PRIMARY KEY upsert conflict target (latest-wins, no history).
    /// `generatedAt` is stored as ISO-8601 TEXT. `payload` is stored verbatim.
    /// `fingerprint` is an optional stable topology-inputs fingerprint (FNV-1a);
    /// nil stores NULL, allowing the governor to skip the full topology read on restart
    /// when inputs are unchanged.
    /// Throws `StorageError.invalidQuery` when `payload` is not valid UTF-8.
    public func writeTopologySnapshot(
        estate: String,
        generatedAt: Date,
        payload: Data,
        fingerprint: String? = nil
    ) async throws

    /// Read the latest topology snapshot payload for `estate`, or the newest across
    /// all estates when `estate` is nil. Equal instants select the smallest estate
    /// by UTF-8 bytes; a missing or non-text estate ranks below a text estate.
    /// Returns nil when no snapshot has been written.
    public func latestTopologySnapshot(estate: String?) async throws -> Data?

    /// Read the persisted topology fingerprint for `estate`.
    /// Returns nil when no snapshot exists, when the row predates v3, or when
    /// the snapshot was written without a fingerprint.
    public func loadTopologyFingerprint(estate: String) async throws -> String?

    // MARK: - DB-layer health

    /// Capture a point-in-time snapshot of the store's own SQLite backend health
    /// (WAL frame count, file size, page/freelist counts). Caller supplies `now`
    /// for determinism — no Date() call inside the store.
    /// Returns nil if the backend does not support introspection (cannot occur for
    /// the SQLite backend).
    public func storageStats(now: Date) async throws -> StorageStats?

    // MARK: - Retention

    /// Delete metric rows with ts < cutoff OR stored ISO-8601 TEXT ts >=
    /// "9999-12-31T23:59:59.000Z": the entire clamp-ceiling second, regardless
    /// of cutoff. Returns the number deleted, including ceiling-second rows.
    /// Rows in the preceding second are kept unless ts < cutoff.
    /// Updates the "retention_cutoff" control row to `cutoff`, not the ceiling.
    /// Caller supplies cutoff and now — no Date() inside. `now` is not read or recorded.
    @discardableResult
    public func deleteMetricsBefore(cutoff: Date, now: Date) async throws -> Int

    /// Delete event rows with ts < cutoff OR stored ISO-8601 TEXT ts >=
    /// "9999-12-31T23:59:59.000Z"; same semantics as deleteMetricsBefore,
    /// including the returned count and "retention_cutoff" control-row update.
    @discardableResult
    public func deleteEventsBefore(cutoff: Date, now: Date) async throws -> Int
}
```

### `MetricRow`

```swift
public struct MetricRow: Sendable {
    public let rowID: UUID        // synthetic primary key
    public let name: String
    public let value: Double
    public let tags: [String: String]
    public let ts: Date           // decoded from ISO-8601 storage
    public let dropboxID: String
}
```

### `EventRow`

```swift
public struct EventRow: Sendable {
    public let rowID: UUID        // synthetic primary key
    public let kind: String       // "capture" or "think"
    public let nounType: Int      // NounType ordinal
    public let rowIDStr: String   // estate entity's row UUID string
    public let estate: String
    public let ts: Date
    public let dropboxID: String
}
```

### `StatsStore.DropboxMetricAggregate`

Nested inside `StatsStore` in the Swift port.

```swift
public final class StatsStore {   // declared inside the class body
public struct DropboxMetricAggregate: Sendable {
    public let dropboxID: String
    public let metricCount: Int
    public let lastMetricTs: String?   // ISO-8601 UTC string, or nil when count is 0

    public init(dropboxID: String, metricCount: Int, lastMetricTs: String?)
}
}
```

### `StatsStoreSchema`

```swift
public enum StatsStoreSchema {
    // Table names
    public static let metricSamplesTable: String   // "metric_samples"
    public static let eventSamplesTable: String    // "event_samples"
    public static let controlTable: String         // "control"

    // Column names (shared)
    public static let tsColumn: String             // "ts"
    public static let dropboxIDColumn: String      // "dropbox_id"

    // metric_samples columns
    public static let nameColumn: String           // "name"
    public static let valueColumn: String          // "value"
    public static let tagsColumn: String           // "tags"

    // event_samples columns
    public static let kindColumn: String           // "kind"
    public static let nounTypeColumn: String       // "noun_type"
    public static let rowIDColumn: String          // "estate_row_id"
    public static let estateColumn: String         // "estate"

    // control table columns
    public static let keyColumn: String            // "key"
    public static let controlValueColumn: String   // "value"

    // Well-known control keys
    public static let monitoringKey: String        // "monitoring"
    public static let monitoringSourceKey: String  // "monitoring_source"
    public static let retentionCutoffKey: String   // "retention_cutoff"

    // topology_snapshots table (v2)
    public static let topologySnapshotsTable: String       // "topology_snapshots"
    public static let generatedAtColumn: String            // "generated_at"
    public static let payloadColumn: String                // "payload"
    public static let topologyFingerprintColumn: String    // "topology_fingerprint"
}
```

### `PersistenceStatsSink`

```swift
public struct PersistenceStatsSink: StatsSink {

    /// Create a PersistenceStatsSink.
    /// - store: Must be opened before samples arrive; samples that arrive
    ///   while it is not open are refused by the store and dropped.
    /// - dropboxID: Stable identifier for this consumer (e.g. "aria-mcp-<uuid>").
    public init(store: StatsStore, dropboxID: String)

    /// Deliver one sample to the store.
    ///
    /// Checks the in-flight cap, then dispatches an async Task that reads the
    /// store monitoring flag and, if it is "1", inserts the row.
    /// Errors logged, never thrown. Never blocks the caller.
    ///
    /// **Error logging (SPEC §8)**: a not-open refusal
    /// (`StatsStore.isNotOpenRefusal`) drops the sample, is counted, and is
    /// logged once per condition: the first refusal after construction or
    /// after the last successful flag read logs
    /// "PersistenceStatsSink: StatsStore refused the sample: not open; samples
    /// are dropped until the store is opened"; later refusals in the same
    /// condition log nothing. Any other error is logged per sample as
    /// "PersistenceStatsSink: monitoring flag read failed: <error>" or
    /// "PersistenceStatsSink: store write failed: <error>".
    ///
    /// **Backpressure cap (Swift only)**: if 64 Tasks are already
    /// in flight, the sample is silently dropped and the call returns
    /// immediately — no log is emitted and no error is reported. This bounds
    /// memory growth under sustained high-rate emission (issue #48). The
    /// 64-slot cap is generous for any realistic workload. Callers that need
    /// guaranteed delivery under backpressure must queue samples ahead of
    /// this sink. The Rust leg is synchronous and has no equivalent cap.
    public func receive(_ sample: StatSample)
}
```

---

## Rust

### `StatsStore`

```rust
pub struct StatsStore { /* private */ }

impl StatsStore {
    /// Current schema version (7).
    pub const SCHEMA_VERSION: i32;

    /// The current stats store layout, without upgrade steps; the Rust twin of
    /// Swift `StatsStore.schema`.
    pub fn schema() -> SchemaDeclaration;

    /// Create a StatsStore backed by SQLite at `path`, in the `created` state
    /// (SPEC §4.5). Call `open()` before I/O: until `open()` succeeds on this
    /// instance, every public I/O method returns the not-open refusal, even if
    /// the file already holds the tables.
    pub fn new(path: &str) -> Result<Self, StorageError>;

    /// Open the store: declare the schema on this store's own storage instance
    /// (the only declaration point) and seed control rows (seed-if-absent),
    /// matching Swift. It runs no migration and no monitoring-default step. A
    /// store whose ledger version is below `SCHEMA_VERSION` returns
    /// `ObserverSinkError::MigrationRequired` and nothing is written; every other
    /// failure is `ObserverSinkError::Storage`. On success the store is
    /// `opened`. Idempotent on an opened store; a failed open leaves the state
    /// unchanged. Returns the not-open refusal on a closed store, without
    /// touching storage. A `close()` that starts while `open()` runs waits for
    /// it, and the store ends `closed`.
    pub fn open(&self) -> Result<(), ObserverSinkError>;

    /// Close the store. Sets the `closed` state (terminal) from any state, so
    /// every new I/O call and `open()` returns the not-open refusal; then
    /// blocks until every call already admitted has returned, then closes the
    /// storage. Idempotent; concurrent calls all wait. Never call it from
    /// inside a call on the same store (the seed hook included): it would wait
    /// on that call.
    pub fn close(&self) -> Result<(), StorageError>;

    // Not-open refusal
    /// The reason carried by the not-open refusal,
    /// `StorageError::BackendUnavailable { reason: NOT_OPEN_REASON.to_string() }`,
    /// returned by every public I/O method before a successful `open()` and
    /// after `close()`, and by `open()` after `close()`. Byte-identical to
    /// Swift's `StatsStore.notOpenReason`.
    pub const NOT_OPEN_REASON: &'static str;
    // "StatsStore is not open: call open() before any read or write; a closed store cannot be reopened"

    /// True only for `StorageError::BackendUnavailable` whose reason is exactly
    /// `NOT_OPEN_REASON`, bare or wrapped as `ObserverSinkError::Storage`
    /// (ADR 0289); any other reason or variant, and
    /// `ObserverSinkError::MigrationRequired`, give false. One call takes either
    /// error type.
    pub fn is_not_open_refusal<E: Clone + Into<ObserverSinkError>>(error: &E) -> bool;

    // Monitoring flag
    pub fn is_monitoring_enabled(&self) -> Result<bool, StorageError>;
    /// Writes monitoring_source = "user" before the flag. The upgrade routine's
    /// monitoring step runs in one BEGIN IMMEDIATE transaction, so it never
    /// overwrites this write.
    pub fn set_monitoring_enabled(&self, enabled: bool) -> Result<(), StorageError>;

    // Write
    pub fn insert_metric(
        &self,
        name: &str,
        value: f64,
        tags: &BTreeMap<String, String>,
        ts: f64,
        dropbox_id: &str,
    ) -> Result<(), StorageError>;

    pub fn insert_event(
        &self,
        kind: &str,
        noun_type: i64,
        row_id: &str,
        estate: &str,
        ts: f64,
        dropbox_id: &str,
    ) -> Result<(), StorageError>;

    // Read
    pub fn query_metrics(
        &self,
        dropbox_id: Option<&str>,
    ) -> Result<Vec<MetricRow>, StorageError>;

    /// Hard cap applied to any supplied limit in query_metrics_by_names.
    /// Mirrors Swift `maxMetricRowsPerNamedQuery`.
    pub const MAX_METRIC_ROWS_PER_NAMED_QUERY: usize; // 8192

    /// Query metrics matching any of `names`, optionally filtered by dropbox.
    /// Empty `names` returns [] after the not-open check.
    /// When `limit` is None, ordered by ts ascending (full history).
    /// When `limit` is Some, ordered by ts descending (most-recent first,
    /// capped); the value is clamped to `MAX_METRIC_ROWS_PER_NAMED_QUERY`.
    pub fn query_metrics_by_names(
        &self,
        names: &[&str],
        dropbox_id: Option<&str>,
        limit: Option<usize>,
    ) -> Result<Vec<MetricRow>, StorageError>;

    /// Return the single most-recent MetricRow for each (name, dropbox_id) pair.
    /// Issues one indexed query per pair — O(log n) regardless of total table size.
    pub fn query_latest_metrics_by_names_and_dropboxes(
        &self,
        names: &[&str],
        dropbox_ids: &[&str],
    ) -> Result<Vec<MetricRow>, StorageError>;

    /// Return per-dropbox aggregate (count + last ts ISO-8601) for the given IDs.
    /// A dropbox with zero rows is still returned (metric_count=0, last_metric_ts=None).
    pub fn query_metric_aggregates_by_dropbox(
        &self,
        dropbox_ids: &[&str],
    ) -> Result<Vec<DropboxMetricAggregate>, StorageError>;

    /// Count total metric rows — SQL COUNT(*), no row decoding.
    pub fn count_metrics(&self) -> Result<usize, StorageError>;

    pub fn query_events(
        &self,
        dropbox_id: Option<&str>,
    ) -> Result<Vec<EventRow>, StorageError>;

    // Topology snapshot (v2)

    /// Write or replace the topology snapshot for `estate` (latest-wins upsert).
    /// `generated_at_secs` is Unix epoch seconds; stored as ISO-8601 TEXT.
    /// `payload` must be valid UTF-8 (guaranteed at compile time by &str).
    /// `fingerprint` is an optional stable topology-inputs fingerprint; None stores NULL.
    pub fn write_topology_snapshot(
        &self,
        estate: &str,
        generated_at_secs: f64,
        payload: &str,
        fingerprint: Option<&str>,
    ) -> Result<(), StorageError>;

    /// Bytes variant of `write_topology_snapshot`. Performs lossy UTF-8 conversion
    /// (invalid bytes → U+FFFD). Use when the caller cannot guarantee valid UTF-8.
    pub fn write_topology_snapshot_bytes(
        &self,
        estate: &str,
        generated_at_secs: f64,
        payload: &[u8],
        fingerprint: Option<&str>,
    ) -> Result<(), StorageError>;

    /// Read the latest topology snapshot payload (JSON string) for `estate`, or the
    /// newest across all estates when `estate` is None. Equal instants select the
    /// smallest estate by UTF-8 bytes; a missing or non-text estate ranks below
    /// a text estate. Returns None when absent.
    pub fn latest_topology_snapshot(
        &self,
        estate: Option<&str>,
    ) -> Result<Option<String>, StorageError>;

    /// Read the persisted topology fingerprint for `estate`. Returns None when
    /// absent, when the row predates v3, or when written without a fingerprint.
    pub fn load_topology_fingerprint(
        &self,
        estate: &str,
    ) -> Result<Option<String>, StorageError>;

    // DB-layer health

    /// Capture a point-in-time snapshot of the store's own SQLite backend health.
    /// `now_secs` is Unix epoch seconds (caller supplies the clock).
    /// Returns Some(StorageStats) for the SQLite backend; None is a forward-compat stub.
    pub fn storage_stats(
        &self,
        now_secs: i64,
    ) -> Result<Option<StorageStats>, StorageError>;

    // Retention
    /// Delete metric rows with ts < the ISO-8601 encoding of cutoff_epoch_secs
    /// OR stored ISO-8601 TEXT ts >= "9999-12-31T23:59:59.000Z": the entire
    /// clamp-ceiling second, regardless of cutoff. Returns the number deleted,
    /// including ceiling-second rows. Rows in the preceding second are kept
    /// unless ts < cutoff. Updates "retention_cutoff" to the encoded cutoff,
    /// not the ceiling. Caller supplies the clock; now_epoch_secs is not read.
    pub fn delete_metrics_before(
        &self,
        cutoff_epoch_secs: f64,
        _now_epoch_secs: f64,
    ) -> Result<usize, StorageError>;

    /// Delete event rows with ts < the ISO-8601 encoding of cutoff_epoch_secs
    /// OR stored ISO-8601 TEXT ts >= "9999-12-31T23:59:59.000Z"; same semantics
    /// as delete_metrics_before, including the returned count and
    /// "retention_cutoff" control-row update. now_epoch_secs is not read.
    pub fn delete_events_before(
        &self,
        cutoff_epoch_secs: f64,
        _now_epoch_secs: f64,
    ) -> Result<usize, StorageError>;
}
```

### `MetricRow`

```rust
pub struct MetricRow {
    pub row_id: Uuid,
    pub name: String,
    pub value: f64,
    pub tags: BTreeMap<String, String>,
    pub ts_epoch: f64,   // epoch seconds decoded from ISO-8601 storage
    pub dropbox_id: String,
}
```

### `EventRow`

```rust
pub struct EventRow {
    pub row_id: Uuid,
    pub kind: String,           // "capture" or "think"
    pub noun_type: i64,
    pub estate_row_id: String,  // substrate entity's row UUID string
    pub estate: String,
    pub ts_epoch: f64,
    pub dropbox_id: String,
}
```

### `DropboxMetricAggregate`

```rust
#[derive(Debug, Clone)]
pub struct DropboxMetricAggregate {
    pub dropbox_id: String,
    pub metric_count: usize,
    pub last_metric_ts: Option<String>,   // ISO-8601 UTC, or None when count is 0
}
```

### `StatsStoreSchema`

```rust
pub struct StatsStoreSchema;

impl StatsStoreSchema {
    pub const METRIC_SAMPLES_TABLE: &'static str;   // "metric_samples"
    pub const EVENT_SAMPLES_TABLE: &'static str;    // "event_samples"
    pub const CONTROL_TABLE: &'static str;          // "control"
    pub const TS_COLUMN: &'static str;              // "ts"
    pub const DROPBOX_ID_COLUMN: &'static str;      // "dropbox_id"
    pub const NAME_COLUMN: &'static str;            // "name"
    pub const VALUE_COLUMN: &'static str;           // "value"
    pub const TAGS_COLUMN: &'static str;            // "tags"
    pub const KIND_COLUMN: &'static str;            // "kind"
    pub const NOUN_TYPE_COLUMN: &'static str;       // "noun_type"
    pub const ROW_ID_COLUMN: &'static str;          // "estate_row_id"
    pub const ESTATE_COLUMN: &'static str;          // "estate"
    pub const KEY_COLUMN: &'static str;             // "key"
    pub const CONTROL_VALUE_COLUMN: &'static str;   // "value"
    pub const MONITORING_KEY: &'static str;             // "monitoring"
    pub const MONITORING_SOURCE_KEY: &'static str;      // "monitoring_source"
    pub const RETENTION_CUTOFF_KEY: &'static str;       // "retention_cutoff"

    // topology_snapshots table (v2)
    pub const TOPOLOGY_SNAPSHOTS_TABLE: &'static str;   // "topology_snapshots"
    pub const GENERATED_AT_COLUMN: &'static str;        // "generated_at"
    pub const PAYLOAD_COLUMN: &'static str;             // "payload"
    pub const TOPOLOGY_FINGERPRINT_COLUMN: &'static str; // "topology_fingerprint"
}
```

### `PersistenceStatsSink`

```rust
pub struct PersistenceStatsSink { /* private */ }

impl PersistenceStatsSink {
    /// Create a PersistenceStatsSink.
    /// store must already be opened; samples that arrive while it is not
    /// open are refused by the store and dropped.
    pub fn new(store: Arc<StatsStore>, dropbox_id: String) -> Self;
}

impl StatsSink for PersistenceStatsSink {
    /// Synchronous. Checks the store monitoring flag, inserts if on; a flag
    /// read error discards the sample. Errors printed to stderr, never panicked;
    /// the print is best effort, and a failed stderr write (EPIPE, for one) is
    /// dropped without a panic or a change to the counts.
    /// A not-open refusal (`StatsStore::is_not_open_refusal`) drops the sample,
    /// is counted, and is logged once per condition (the first refusal after
    /// construction or after the last successful flag read), with the same
    /// line as Swift (SPEC §8). Any other error is logged per sample as
    /// "PersistenceStatsSink: monitoring flag read failed: <error>" or
    /// "PersistenceStatsSink: store write failed: <error>".
    fn receive(&self, sample: StatSample);
}
```

---

## Schema migrations (`ObserverSinkSchemaMigrations`)

The upgrade routine is a separate product, Swift `ObserverSinkSchemaMigrations`
and Rust crate `observer-sink-schema-migrations`
(`packages/libs/ObserverSink/rust/schema-migrations/`). The `ObserverSink`
library does not link it (SPEC §5).

### Swift

```swift
public func upgradeStatsStore(
    at url: URL,
    admission: SchemaUpgradeAdmission?
) async throws -> StatsStoreUpgrade

public struct StatsStoreUpgrade: Sendable, Equatable {
    public let fromVersion: Int   // initial version, or zero when unstamped
    public let toVersion: Int     // unchanged when no upgrade ran

    public init(fromVersion: Int, toVersion: Int)
}
```

A nil `admission` throws PersistenceKit's `SchemaUpgradeNotAdmitted` before
storage is touched. A missing file returns zero for both versions and is not
created.

### Rust

```rust
pub fn upgrade_stats_store(
    path: &str,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<StatsStoreUpgrade, StatsStoreUpgradeError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatsStoreUpgrade {
    pub from_version: i32,   // zero for a missing store or ledger entry
    pub to_version: i32,
}

#[derive(Debug)]
pub enum StatsStoreUpgradeError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    Storage(StorageError),
}
```

---

## Swift/Rust Concordance

The complete top-level public surface of ObserverSink, one row per public
concept, each present in BOTH ports. The Swift and Rust shapes were read from
the sections above; the schema-name constants are itemised separately in the
schema-constants parity table that follows. Status `Confirmed` means the two
ports agree under the conformance suite cited.

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Stats store | `StatsStore` (final class) | `StatsStore` (struct) | public / pub | Swift `async` `Sendable` `final class` (not an actor: calls run concurrently) / Rust sync `struct`; same SQLite schema + control rows; same `open()` seed and monitoring-default migration rules (SPEC §6); same lifecycle `created` → `opened` → `closed` (SPEC §4.5) | `conformance.rs` / `ObserverSinkConformanceTests.swift`; lifecycle: `lifecycle.rs` / `StatsStoreLifecycleTests.swift` | Confirmed |
| Not-open refusal reason | `StatsStore.notOpenReason` (static let `String`) | `StatsStore::NOT_OPEN_REASON` (assoc const `&'static str`) | public / pub | Byte-identical text; carried by `backendUnavailable(reason:)` / `BackendUnavailable { reason }` from every public I/O method before `open()` and after `close()`, and from `open()` after `close()` | `lifecycle.rs` / `StatsStoreLifecycleTests.swift` (refusal before open, unopened second instance, closed store) | Confirmed |
| Not-open refusal predicate | `StatsStore.isNotOpenRefusal(_:)` (static func, `any Error`) | `StatsStore::is_not_open_refusal` (assoc fn, `<E: Clone + Into<ObserverSinkError>>(&E)`) | public / pub | True only for the backend-unavailable case with exactly the not-open reason, bare or wrapped in `ObserverSinkError`'s storage case (ADR 0289). Swift takes any error (other types give false); Rust takes `StorageError` or `ObserverSinkError` by reference, in one call | `lifecycle_unit.rs` / `StatsStoreLifecycleUnitTests.swift` (`notOpenRefusalIsIdentified` / `not_open_refusal_is_identified`) | Confirmed |
| Older-store refusal | `ObserverSinkError.migrationRequired(stored: Int, required: Int)` (public enum `ObserverSinkError: Error, Equatable`, with `case storage(StorageError)` for every other open failure), thrown by `open()` | `ObserverSinkError::MigrationRequired { stored: i32, required: i32 }` (pub enum, with `Storage(StorageError)`), returned by `open()` | public / pub | `open()` on a store whose `ObserverSink` ledger version is below `schemaVersion` / `SCHEMA_VERSION` refuses with it and writes nothing; `open()` reads the ledger version itself before declaring the schema (SPEC §4.5 Status), and PersistenceKit's below-version refusal is mapped by case, never by text; `mootx01 upgrade` runs the hops (SPEC §4.5, §5; ADR 0205). The I/O methods keep returning `StorageError` | `StatsStoreUpgradeTests.swift` `oldStoreOpenRefusesWithoutChangingFile` (arguments `1...6`) / `upgrade_stats_store_tests.rs` `old_store_open_refuses_without_changing_file_v1`..`_v6` | Confirmed |
| Upgrade routine | `upgradeStatsStore(at:admission:)` (`async throws`) | `upgrade_stats_store(path, admission)` | public / pub | Takes a `URL` / `&str` path and an optional `SchemaUpgradeAdmission`; refuses without admission (SPEC §5) | `StatsStoreUpgradeTests.swift` / `upgrade_stats_store_tests.rs` | Confirmed |
| Upgrade result | `StatsStoreUpgrade` (`fromVersion`, `toVersion`: `Int`) | `StatsStoreUpgrade` (`from_version`, `to_version`: `i32`) | public / pub | Ledger versions before and after; equal when no upgrade ran | `StatsStoreUpgradeTests.swift` / `upgrade_stats_store_tests.rs` | Confirmed |
| Upgrade failure | thrown errors (`SchemaUpgradeNotAdmitted` without admission) | `StatsStoreUpgradeError` (`NotAdmitted`, `Storage`) | public / pub | Swift has no ObserverSink error type for the routine; Rust returns one enum | `upgradeWithoutAdmissionRefusesWithoutChangingFile` / `upgrade_without_admission_refuses_without_changing_file` | Confirmed |
| Filtered metric query | `queryMetricsByNames(_:dropboxID:limit:)` | `query_metrics_by_names` | public / pub | SQL IN predicate on name set; optional dropbox filter; optional limit (when set, ordering flips to ts DESC and the value is clamped to `maxMetricRowsPerNamedQuery` / `MAX_METRIC_ROWS_PER_NAMED_QUERY` = 8192). Swift `Set<String>` / Rust `&[&str]`. | `ObserverSinkConformanceTests.swift` / `conformance.rs` (name-set filtering, empty set, direct dropbox filter, clamp) | Confirmed |
| Metric count | `countMetrics()` | `count_metrics` | public / pub | SQL COUNT(*) on `metric_samples`; no row decoding. | `ObserverSinkConformanceTests.swift` / `conformance.rs` (`countMetricsReturnsCorrectCount` / `count_metrics_returns_correct_count`) | Confirmed |
| Latest-per-pair query | `queryLatestMetricsByNamesAndDropboxes(_:dropboxIDs:)` | `query_latest_metrics_by_names_and_dropboxes` | public / pub | One `WHERE name=? AND dropbox_id=? ORDER BY ts DESC LIMIT 1` query per (name, dropboxID) pair; the schema declares an index on `(dropbox_id, name, ts)`. | `conformance.rs` / `ObserverSinkConformanceTests.swift` | Confirmed |
| Dropbox aggregates | `queryMetricAggregatesByDropbox(forDropboxIDs:)` | `query_metric_aggregates_by_dropbox` | public / pub | COUNT(*) + single-row ts probe per dropbox; returns `DropboxMetricAggregate`. | `conformance.rs` / `ObserverSinkConformanceTests.swift` | Confirmed |
| Dropbox metric aggregate | `StatsStore.DropboxMetricAggregate` (nested struct) | `DropboxMetricAggregate` (struct) | public / pub | Swift `lastMetricTs: String?` / Rust `last_metric_ts: Option<String>`; `metricCount: Int` / `metric_count: usize`; same semantics. | `conformance.rs` / `ObserverSinkConformanceTests.swift` | Confirmed |
| Topology snapshot write | `writeTopologySnapshot(estate:generatedAt:payload:fingerprint:)` | `write_topology_snapshot` + `write_topology_snapshot_bytes` | public / pub | Swift takes `Date` + `Data`; Rust takes `f64` epoch secs + `&str` (bytes variant via lossy UTF-8). Latest-wins upsert on estate PK. Fingerprint column nullable. | `conformance.rs` / `ObserverSinkConformanceTests.swift` | Confirmed |
| Topology snapshot read | `latestTopologySnapshot(estate:)` | `latest_topology_snapshot` | public / pub | Swift returns `Data?`; Rust returns `Option<String>` (UTF-8 payload). Both return nil/None when no snapshot yet. nil estate selects newest across all estates; equal instants select the smallest estate by UTF-8 bytes, with missing or non-text estates ranked below text estates. | `conformance.rs` / `ObserverSinkConformanceTests.swift` | Confirmed |
| Topology fingerprint | `loadTopologyFingerprint(estate:)` | `load_topology_fingerprint` | public / pub | Returns nil/None when absent, row predates v3, or no fingerprint written. | `conformance.rs` / `ObserverSinkConformanceTests.swift` | Confirmed |
| DB-layer health | `storageStats(now:)` | `storage_stats(now_secs:)` | public / pub | Swift `now: Date` / Rust `now_secs: i64` (epoch seconds). Returns `StorageStats?` / `Option<StorageStats>`. Always Some for SQLite backend. | `conformance.rs` / `ObserverSinkConformanceTests.swift` | Confirmed |
| Metric row | `MetricRow` | `MetricRow` | public / pub | Swift `ts: Date` (decoded from ISO-8601) / Rust `ts_epoch: f64`; `rowID: UUID` / `row_id: Uuid`; same fields otherwise | `conformance.rs` / `ObserverSinkConformanceTests.swift` | Confirmed |
| Event row | `EventRow` | `EventRow` | public / pub | Swift `nounType: Int`/`ts: Date` / Rust `noun_type: i64`/`ts_epoch: f64`; Swift `rowIDStr` / Rust `estate_row_id`; same fields otherwise | `conformance.rs` / `ObserverSinkConformanceTests.swift` | Confirmed |
| Schema-name namespace | `StatsStoreSchema` (enum-of-statics) | `StatsStoreSchema` (unit struct + consts) | public / pub | Swift caseless enum of `static let` / Rust `pub struct` with `pub const`s; same string values (see schema-constants table below) | `conformance.rs` / `ObserverSinkConformanceTests.swift` | Confirmed |
| Persistence stats sink | `PersistenceStatsSink` | `PersistenceStatsSink` | public / pub | Swift `struct: StatsSink` (async Task for I/O; 64-slot in-flight cap: samples dropped silently when cap is reached) / Rust `struct impl StatsSink` (sync; no in-flight cap); both gate on the store monitoring flag and never throw to the caller; both log a not-open refusal once per condition and other errors per sample, best effort (SPEC §8) | `conformance.rs` / `ObserverSinkConformanceTests.swift`; refusal: `tests/integration/sink_tests.rs` / `StatsStoreLifecycleTests.swift` (`sinkSurfacesNotOpenRefusalOnce` / `sink_surfaces_not_open_refusal_once`); broken `stderr` (Rust only, SPEC §9 item 19): `tests/integration/sink_tests.rs` `sink_logging_never_panics_on_broken_stderr` | Confirmed |

Shape differences across ports:
- `write_topology_snapshot_bytes` is Rust-only (Swift rejects invalid UTF-8 at runtime; Rust provides a lossy-conversion variant as a separate function).
- Swift `DropboxMetricAggregate` is nested in `StatsStore`; Rust's is a top-level struct.
- `StorageStats` is re-exported from `persistence_kit` in the Rust crate so callers of `storage_stats` need not declare a direct `persistence_kit` dependency.
- Rust `StatsStore::close` returns `Result<(), StorageError>`; Swift `StatsStore.close()` is `async` and returns `Void`. The signatures differ only; the behaviour is the same in both ports: the store is closed for good, every later I/O call and `open()` refuses with the not-open refusal, and `close()` returns only after the calls already admitted have returned (SPEC §4.5).
- `StatsStore.isNotOpenRefusal(_:)` takes `any Error` in Swift (a non-`StorageError`, non-`ObserverSinkError` gives false); Rust's `is_not_open_refusal` takes `&E` for `E` = `StorageError` (what every Rust I/O method returns) or `ObserverSinkError` (what `open()` returns): one call for either.
- `PersistenceStatsSink.receive(_:)` has a 64-slot in-flight Task cap in Swift (issue #48): when the cap is reached the sample is dropped silently (no log, no error). The Rust leg is synchronous and has no equivalent cap.
- `StatsStore::set_seed_hook` and the sink's two refusal counters (`not_open_refusals`, `not_open_refusal_logs`) are test-only `pub` items behind the Rust crate's opt-in, non-default `test-seams` feature, which the crate's own test runner turns on for every test run of the crate, and which no default or dependent build enables. A default build has none of them, and they are not a supported API.

`StatsSink` and `StatSample` are the contract surface of IntellectusLib (documented in its own concordance) and are referenced here, not redeclared.

---

## Schema constants parity table

| Swift | Rust | Value |
|---|---|---|
| `StatsStoreSchema.metricSamplesTable` | `StatsStoreSchema::METRIC_SAMPLES_TABLE` | `"metric_samples"` |
| `StatsStoreSchema.eventSamplesTable` | `StatsStoreSchema::EVENT_SAMPLES_TABLE` | `"event_samples"` |
| `StatsStoreSchema.controlTable` | `StatsStoreSchema::CONTROL_TABLE` | `"control"` |
| `StatsStoreSchema.topologySnapshotsTable` | `StatsStoreSchema::TOPOLOGY_SNAPSHOTS_TABLE` | `"topology_snapshots"` |
| `StatsStoreSchema.tsColumn` | `StatsStoreSchema::TS_COLUMN` | `"ts"` |
| `StatsStoreSchema.dropboxIDColumn` | `StatsStoreSchema::DROPBOX_ID_COLUMN` | `"dropbox_id"` |
| `StatsStoreSchema.nameColumn` | `StatsStoreSchema::NAME_COLUMN` | `"name"` |
| `StatsStoreSchema.valueColumn` | `StatsStoreSchema::VALUE_COLUMN` | `"value"` |
| `StatsStoreSchema.tagsColumn` | `StatsStoreSchema::TAGS_COLUMN` | `"tags"` |
| `StatsStoreSchema.kindColumn` | `StatsStoreSchema::KIND_COLUMN` | `"kind"` |
| `StatsStoreSchema.nounTypeColumn` | `StatsStoreSchema::NOUN_TYPE_COLUMN` | `"noun_type"` |
| `StatsStoreSchema.rowIDColumn` | `StatsStoreSchema::ROW_ID_COLUMN` | `"estate_row_id"` |
| `StatsStoreSchema.estateColumn` | `StatsStoreSchema::ESTATE_COLUMN` | `"estate"` |
| `StatsStoreSchema.keyColumn` | `StatsStoreSchema::KEY_COLUMN` | `"key"` |
| `StatsStoreSchema.controlValueColumn` | `StatsStoreSchema::CONTROL_VALUE_COLUMN` | `"value"` |
| `StatsStoreSchema.monitoringKey` | `StatsStoreSchema::MONITORING_KEY` | `"monitoring"` |
| `StatsStoreSchema.monitoringSourceKey` | `StatsStoreSchema::MONITORING_SOURCE_KEY` | `"monitoring_source"` |
| `StatsStoreSchema.retentionCutoffKey` | `StatsStoreSchema::RETENTION_CUTOFF_KEY` | `"retention_cutoff"` |
| `StatsStoreSchema.generatedAtColumn` | `StatsStoreSchema::GENERATED_AT_COLUMN` | `"generated_at"` |
| `StatsStoreSchema.payloadColumn` | `StatsStoreSchema::PAYLOAD_COLUMN` | `"payload"` |
| `StatsStoreSchema.topologyFingerprintColumn` | `StatsStoreSchema::TOPOLOGY_FINGERPRINT_COLUMN` | `"topology_fingerprint"` |

---
