// StatsStore.swift
//
// Over 150 lines: every member here uses the class's private state
// (storage, logger, gate, admitIO) or is a private helper only
// this file calls, or is the internal test seam `seedInsertHook`, and Swift `private` does not cross files.
//
// Schema tables:
//
//   metric_samples     — metric observations (name, value, tags as JSON, ts)
//   event_samples      — topology events (kind, noun_type, row_id, estate, ts)
//   control            — global on/off flag row + retention metadata
//   topology_snapshots — latest governor-computed topology payload per estate
//
// Lifecycle (per instance): created -> opened -> closed, closed is terminal.
// Timestamp invariant (schema rule: TEXT dates, never REAL):
//   All ts columns are stored as TEXT (ISO-8601 UTC).
//   The `ts: Double` (epoch seconds) from StatSample is converted at the
//   store boundary in insertMetric / insertEvent. No REAL timestamp columns exist.
//
// Retention:
//   deleteMetricsBefore(cutoff:now:) and deleteEventsBefore(cutoff:now:) delete
//   rows before the caller-supplied cutoff and all rows in the year-9999
//   clamp-ceiling second, regardless of cutoff. No Date() call happens inside
//   the store, so retention stays deterministic.
//
// Dropbox identity:
//   Each consumer (one per process / app instance) passes a `dropboxID` when
//   inserting rows so the manager can attribute traffic. Consumers write their
//   rows directly into the shared stats store file. PersistenceKit opens it in
//   WAL mode: readers run beside one writer, and writers from different
//   processes take turns under busy_timeout.
//
// Monitoring on/off flag:
//   The `control` table holds a row with key="monitoring" and value="1" (on)
//   or "0" (off). PersistenceStatsSink reads this row on each receive() call
//   and short-circuits when value="0". MootManager, ResidentDaemon and
//   moot-bridge write the row; the sink reads it. The row, not a memory-mapped
//   flag, is the signal.

import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import PersistenceKitSQLite

// MARK: - StatsStore

/// Manages the SQLite stats store for the MOOTx01 manager pipeline.
public final class StatsStore: Sendable {

    // MARK: - Private state

    private let storage: SQLiteStorage
    private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ObserverSink")

    /// Test seam for the lost-seed race. `nil` in production.
    ///
    /// When set, `seedControlIfAbsent` calls it with the control key after its
    /// fast-path existence check and before the insert transaction. A test uses
    /// it to make a second writer land a row in that gap, which is the window the
    /// lost-seed race needs. Set only through the internal `init(url:seedInsertHook:)`;
    /// no public API exposes it.
    let seedInsertHook: (@Sendable (String) async throws -> Void)?

    /// This instance's lifecycle state and its admitted calls still running.
    /// `close()` waits on it so no admitted call meets a closed storage.
    private let gate = StatsStoreAdmissionGate()

    // MARK: - Not-open refusal

    /// Admit one I/O call, or throw the not-open refusal unless this instance
    /// is opened. The first statement of every public I/O method, ahead of
    /// argument checks and I/O; the next is `defer { gate.release() }`.
    private func admitIO() throws {
        guard gate.admitIO() else {
            throw StorageError.backendUnavailable(reason: Self.notOpenReason)
        }
    }

    // MARK: - Initialisation

    /// Create a `StatsStore` backed by a SQLite database at `url`.
    ///
    /// The new instance is not open: every public read and write throws the
    /// not-open refusal (`StorageError.backendUnavailable(reason: notOpenReason)`)
    /// until `open()` succeeds on this instance, even if the file already holds
    /// the tables.
    ///
    /// - Parameter url: Filesystem path to the SQLite database file.
    ///   The file is created if it does not exist (SQLite creates it on open).
    /// - Throws: `StorageError` if the connection cannot be established.
    public convenience init(url: URL) throws {
        try self.init(url: url, seedInsertHook: nil)
    }

    /// Internal designated initializer that also installs the lost-seed test seam.
    ///
    /// `init(url:)` passes `nil`, so production never sets the hook. Tests call
    /// this initializer directly to supply `seedInsertHook`.
    ///
    /// - Parameters:
    ///   - url: Filesystem path to the SQLite database file.
    ///   - seedInsertHook: Test seam, called with each control key that
    ///     `seedControlIfAbsent` is about to insert. `nil` in production.
    /// - Throws: `StorageError` if the connection cannot be established.
    init(url: URL, seedInsertHook: (@Sendable (String) async throws -> Void)?) throws {
        self.storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            // Let writers in other processes take turns instead of failing at once with BUSY.
            backend: .sqlite(url: url, busyTimeout: 5.0)
        ))
        self.seedInsertHook = seedInsertHook
    }

    // MARK: - Lifecycle

    /// Opens a new or current store and seeds missing defaults; older stores require `mootx01 upgrade`.
    public func open() async throws {
        guard gate.admitOpen() else {
            throw ObserverSinkError.storage(.backendUnavailable(reason: Self.notOpenReason))
        }
        defer { gate.release() }

        do {
            if case let .version(stored) = try await storage.schemaLedgerVersion(for: Self.schema.kitID),
               stored > 0, stored < Self.schemaVersion {
                throw ObserverSinkError.migrationRequired(stored: stored, required: Self.schemaVersion)
            }
            try await storage.open(schema: Self.schema)

            let isNewMonitoringSeed = try await seedControlIfAbsent(
                key: StatsStoreSchema.monitoringKey, value: "1"
            )
            if isNewMonitoringSeed {
                try await seedControlIfAbsent(
                    key: StatsStoreSchema.monitoringSourceKey, value: "default"
                )
            }
            try await seedControlIfAbsent(
                key: StatsStoreSchema.retentionCutoffKey,
                value: "1970-01-01T00:00:00.000Z"
            )
        } catch let error as StorageError {
            throw ObserverSinkError.storage(error)
        }

        gate.markOpened()
        logger.info("StatsStore opened at version \(StatsStore.schemaVersion)")
    }

    @discardableResult
    private func seedControlIfAbsent(key: String, value: String) async throws -> Bool {
        let existing = try await storage.rowStore.query(
            table: StatsStoreSchema.controlTable,
            where: .eq(
                Column(table: StatsStoreSchema.controlTable, name: StatsStoreSchema.keyColumn),
                .text(key)
            )
        )
        guard existing.isEmpty else { return false }
        // Test seam, run outside the transaction. A second handle that writes
        // while `BEGIN IMMEDIATE` is held would wait on busy_timeout and fail, so
        // the hook fires before the transaction opens. See `seedInsertHook`.
        if let seedInsertHook {
            try await seedInsertHook(key)
        }
        // `.serializable` states the requirement: the check and the insert are one
        // unit. PersistenceKit's SQLite backend begins every isolation level as
        // `BEGIN IMMEDIATE`, so the write lock is taken before the check.
        return try await storage.transaction(isolation: .serializable) {
            (tx: any StorageTransaction) async throws -> Bool in
            let rows = try await tx.rowStore.query(
                table: StatsStoreSchema.controlTable,
                where: .eq(
                    Column(table: StatsStoreSchema.controlTable, name: StatsStoreSchema.keyColumn),
                    .text(key)
                )
            )
            guard rows.isEmpty else { return false }
            _ = try await tx.rowStore.insert(
                table: StatsStoreSchema.controlTable,
                values: [
                    StatsStoreSchema.keyColumn: .text(key),
                    StatsStoreSchema.controlValueColumn: .text(value),
                ]
            )
            return true
        }
    }

    /// Insert or update a control row (upsert). Used by `setMonitoringEnabled`.
    ///
    /// One `upsert` on the `key` primary key. A separate read and write could
    /// collide with a concurrent insert of the same key. A single statement
    /// cannot: on conflict it updates the existing row.
    private func upsertControlValue(key: String, value: String) async throws {
        _ = try await storage.rowStore.upsert(
            table: StatsStoreSchema.controlTable,
            values: [
                StatsStoreSchema.keyColumn: .text(key),
                StatsStoreSchema.controlValueColumn: .text(value),
            ],
            conflictColumns: [StatsStoreSchema.keyColumn]
        )
    }

    /// Close the store cleanly.
    ///
    /// Marks the instance closed (from any state), waits until every call
    /// already admitted (I/O or `open()`) has returned, then closes the
    /// storage. Closed is terminal: from the moment `close()` starts, every
    /// public I/O method and `open()` throw the not-open refusal. Idempotent;
    /// concurrent calls all wait.
    public func close() async {
        await gate.close()
        await storage.close()
    }

    // MARK: - Monitoring flag

    /// Read the current monitoring enabled state from the control table.
    ///
    /// Returns `true` if the "monitoring" row has value "1", `false` otherwise.
    /// This is the authoritative read — the sink calls this on each `receive(_:)`.
    ///
    /// The read is cheap (primary-key lookup on a tiny table). If the row
    /// is absent, returns `false` (safe default).
    ///
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    public func isMonitoringEnabled() async throws -> Bool {
        try admitIO()
        defer { gate.release() }
        let rows = try await storage.rowStore.query(
            table: StatsStoreSchema.controlTable,
            where: .eq(
                Column(table: StatsStoreSchema.controlTable, name: StatsStoreSchema.keyColumn),
                .text(StatsStoreSchema.monitoringKey)
            )
        )
        guard let row = rows.first,
              let valueTyped = row[StatsStoreSchema.controlValueColumn],
              case let .text(v) = valueTyped
        else { return false }
        return v == "1"
    }

    /// Set the monitoring flag and record that the user chose it
    public func setMonitoringEnabled(_ enabled: Bool) async throws {
        try admitIO()
        defer { gate.release() }
        try await upsertControlValue(key: StatsStoreSchema.monitoringSourceKey, value: "user")
        try await storage.rowStore.upsert(
            table: StatsStoreSchema.controlTable,
            values: [
                StatsStoreSchema.keyColumn: .text(StatsStoreSchema.monitoringKey),
                StatsStoreSchema.controlValueColumn: .text(enabled ? "1" : "0"),
            ],
            conflictColumns: [StatsStoreSchema.keyColumn]
        )
    }

    // MARK: - Write: metric samples

    /// Insert one metric observation.
    ///
    /// Called by `PersistenceStatsSink` when a `.metric(...)` sample arrives.
    /// The `ts` Double (epoch seconds) is converted to ISO-8601 TEXT at this
    /// boundary — no REAL timestamp is stored.
    ///
    /// - Parameters:
    ///   - name:       Dot-separated metric name.
    ///   - value:      Measured quantity.
    ///   - tags:       String key-value context. Encoded as JSON TEXT.
    ///   - ts:         Caller-supplied epoch seconds (from StatSample.ts).
    ///   - dropboxID:  Identifier of the consumer that produced this sample.
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    public func insertMetric(
        name: String,
        value: Double,
        tags: [String: String],
        ts: Double,
        dropboxID: String
    ) async throws {
        try admitIO()
        defer { gate.release() }
        let tagsJSON = encodeTagsJSON(tags)
        _ = try await storage.rowStore.insert(
            table: StatsStoreSchema.metricSamplesTable,
            values: [
                "row_id": .uuid(UUID()),
                StatsStoreSchema.nameColumn: .text(name),
                StatsStoreSchema.valueColumn: .float(value),
                StatsStoreSchema.tagsColumn: .text(tagsJSON),
                StatsStoreSchema.tsColumn: .timestamp(Date(timeIntervalSince1970: ts)),
                StatsStoreSchema.dropboxIDColumn: .text(dropboxID),
            ]
        )
    }

    // MARK: - Write: event samples

    /// Insert one topology event.
    ///
    /// Called by `PersistenceStatsSink` when an `.event(...)` sample arrives.
    ///
    /// - Parameters:
    ///   - kind:       EventKind raw string ("capture" or "think").
    ///   - nounType:   NounType ordinal from SubstrateTypes.
    ///   - rowID:      Row UUID string from the estate.
    ///   - estate:     Estate identifier string.
    ///   - ts:         Caller-supplied epoch seconds.
    ///   - dropboxID:  Identifier of the consumer that produced this sample.
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    public func insertEvent(
        kind: String,
        nounType: Int,
        rowID: String,
        estate: String,
        ts: Double,
        dropboxID: String
    ) async throws {
        try admitIO()
        defer { gate.release() }
        _ = try await storage.rowStore.insert(
            table: StatsStoreSchema.eventSamplesTable,
            values: [
                "row_id": .uuid(UUID()),
                StatsStoreSchema.kindColumn: .text(kind),
                StatsStoreSchema.nounTypeColumn: .int(Int64(nounType)),
                StatsStoreSchema.rowIDColumn: .text(rowID),
                StatsStoreSchema.estateColumn: .text(estate),
                StatsStoreSchema.tsColumn: .timestamp(Date(timeIntervalSince1970: ts)),
                StatsStoreSchema.dropboxIDColumn: .text(dropboxID),
            ]
        )
    }

    // MARK: - Topology snapshot

    /// Write or replace the topology snapshot for `estate`.
    ///
    /// The autonomic governor calls this after each topology-recompute duty cycle.
    /// The table uses `estate` as its PRIMARY KEY, so each call overwrites the
    /// previous row — only the current snapshot is kept (latest-wins, no history).
    ///
    /// `generatedAt` is stored as TEXT (ISO-8601 UTC) per the schema timestamp
    /// invariant. `payload` is the JSON-encoded ARIAGraphPayload bytes produced by
    /// the governor; the HTTP server serves them verbatim without re-encoding.
    ///
    /// - Parameters:
    ///   - estate:      Estate identifier string (PRIMARY KEY).
    ///   - generatedAt: Caller-supplied timestamp of when the governor produced this
    ///                  snapshot. No `Date()` call inside the store (determinism rule).
    ///   - payload:     JSON payload bytes. Stored as UTF-8 TEXT.
    ///   - fingerprint: Stable topology-inputs fingerprint (FNV-1a based, process
    ///                  independent) so a restarting governor can skip the full
    ///                  topology read when inputs are unchanged. `nil` leaves the
    ///                  column null (e.g. callers that do not compute a fingerprint).
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    public func writeTopologySnapshot(
        estate: String,
        generatedAt: Date,
        payload: Data,
        fingerprint: String? = nil
    ) async throws {
        try admitIO()
        defer { gate.release() }
        guard let payloadStr = String(data: payload, encoding: .utf8) else {
            // Payload must be valid UTF-8 JSON; the governor always produces valid UTF-8.
            throw StorageError.invalidQuery(detail: "topology snapshot payload is not valid UTF-8")
        }
        try await storage.rowStore.upsert(
            table: StatsStoreSchema.topologySnapshotsTable,
            values: [
                StatsStoreSchema.estateColumn: .text(estate),
                StatsStoreSchema.generatedAtColumn: .timestamp(generatedAt),
                StatsStoreSchema.payloadColumn: .text(payloadStr),
                StatsStoreSchema.topologyFingerprintColumn:
                    fingerprint.map { .text($0) } ?? .null,
            ],
            conflictColumns: [StatsStoreSchema.estateColumn]
        )
    }

    /// Read the latest topology snapshot bytes for `estate`.
    ///
    /// Returns `nil` when no snapshot has been written yet for this estate
    /// (the governor has not completed its first duty cycle). This method does
    /// not read the monitoring flag. The caller should return a
    /// `structurePending: true` response in this case.
    ///
    /// - Parameter estate: Estate identifier string (PRIMARY KEY lookup), or
    ///   `nil` for the newest snapshot across ALL estates. The moot-mgr
    ///   dashboard's default ("all estates") view reads with nil — it does
    ///   not know estate UUIDs; the governor writes one row per estate and
    ///   the newest `generated_at` wins. Equal instants select the smallest
    ///   `estate` in bytewise UTF-8 order.
    /// - Returns: The raw JSON payload `Data`, or `nil` if absent.
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    public func latestTopologySnapshot(estate: String?) async throws -> Data? {
        try admitIO()
        defer { gate.release() }
        let predicate: StoragePredicate? = estate.map { est in
            .eq(
                Column(table: StatsStoreSchema.topologySnapshotsTable,
                       name: StatsStoreSchema.estateColumn),
                .text(est)
            )
        }
        let rows = try await storage.rowStore.query(
            table: StatsStoreSchema.topologySnapshotsTable,
            where: predicate
        )
        // PRIMARY KEY lookup yields ≤1 row; the nil-estate path picks the
        // newest generated_at across estates. SQLite and InMemory read the
        // declared timestamp column as `.timestamp`; `.text` is accepted defensively.
        let newest = rows.max { a, b in
            let aInstant = generatedAtInstant(a[StatsStoreSchema.generatedAtColumn])
            let bInstant = generatedAtInstant(b[StatsStoreSchema.generatedAtColumn])
            guard aInstant == bInstant else { return aInstant < bInstant }
            switch (a[StatsStoreSchema.estateColumn], b[StatsStoreSchema.estateColumn]) {
            case let (.text(aEstate)?, .text(bEstate)?):
                // max selects the smaller estate on ties; String comparison
                // would collapse canonically equivalent but byte-distinct estates.
                return bEstate.utf8.lexicographicallyPrecedes(aEstate.utf8)
            case (.text(_)?, _): return false
            case (_, .text(_)?): return true
            // On equal instants, missing or non-text estates rank below text
            // estates so a malformed row cannot displace an identified estate.
            default: return false
            }
        }
        guard let row = newest,
              let payloadTyped = row[StatsStoreSchema.payloadColumn],
              case let .text(payloadStr) = payloadTyped
        else { return nil }
        return payloadStr.data(using: .utf8)
    }

    /// Read the persisted topology fingerprint for `estate`.
    ///
    /// The autonomic governor calls this once on startup so it can compare the
    /// persisted topology-inputs fingerprint against freshly-computed inputs and
    /// skip the full drawer/tunnel/fact read when they match. Returns `nil` when
    /// no snapshot exists yet, when the row predates the column (null), or when a
    /// snapshot was written without a fingerprint.
    ///
    /// - Parameter estate: Estate identifier string (PRIMARY KEY lookup).
    /// - Returns: The stored fingerprint string, or `nil` if absent/null.
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    public func loadTopologyFingerprint(estate: String) async throws -> String? {
        try admitIO()
        defer { gate.release() }
        let rows = try await storage.rowStore.query(
            table: StatsStoreSchema.topologySnapshotsTable,
            where: .eq(
                Column(table: StatsStoreSchema.topologySnapshotsTable,
                       name: StatsStoreSchema.estateColumn),
                .text(estate)
            )
        )
        // PRIMARY KEY lookup yields ≤1 row. The column is written as `.text` or
        // `.null`; the backend may read it back as `.text` (SQLite/InMemory) — any
        // non-text representation (null, absent) yields nil.
        guard let row = rows.first,
              let cell = row[StatsStoreSchema.topologyFingerprintColumn],
              case let .text(fingerprint) = cell
        else { return nil }
        return fingerprint
    }

    /// The `generated_at` cell as a comparable instant. SQLite and InMemory
    /// return `.timestamp(Date)`; `.text` is parsed defensively with the codec.
    /// Absent or unparseable values fall back to `.distantPast`.
    private func generatedAtInstant(_ value: TypedValue?) -> Date {
        switch value {
        case let .timestamp(d)?: return d
        case let .text(s)?: return ISO8601.date(from: s) ?? .distantPast
        default: return .distantPast
        }
    }

    // MARK: - Read: metric samples

    /// Query metric samples, optionally filtering by dropbox.
    ///
    /// Returns rows ordered by `ts` ascending (oldest first).
    ///
    /// - Parameter dropboxID: If non-nil, only rows from this dropbox are returned.
    /// - Returns: Array of `MetricRow` structs.
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    public func queryMetrics(dropboxID: String? = nil) async throws -> [MetricRow] {
        try admitIO()
        defer { gate.release() }
        let predicate: StoragePredicate? = dropboxID.map { id in
            .eq(Column(table: StatsStoreSchema.metricSamplesTable,
                       name: StatsStoreSchema.dropboxIDColumn), .text(id))
        }
        let rows = try await storage.rowStore.query(
            table: StatsStoreSchema.metricSamplesTable,
            where: predicate,
            orderBy: [OrderClause(column: Column(
                table: StatsStoreSchema.metricSamplesTable,
                name: StatsStoreSchema.tsColumn
            ), direction: .ascending)],
            limit: nil,
            offset: nil
        )
        return rows.compactMap(MetricRow.init(storageRow:))
    }

    /// Query metric samples whose `name` is in `names`.
    ///
    /// Issues a `WHERE name IN (...)` predicate — reads only the named rows
    /// rather than the full table. Use this in all hot read-API paths instead of
    /// `queryMetrics(dropboxID:)` + Swift-side filter.
    ///
    /// - Parameters:
    ///   - names: The set of metric names to retrieve. If empty, returns [] immediately.
    ///   - dropboxID: Optional additional filter by dropbox. nil = all dropboxes.
    ///   - limit: Optional row cap. When supplied, ordering flips to ts
    ///     descending (most-recent first) and the effective limit is clamped
    ///     to `maxMetricRowsPerNamedQuery` — the store enforces the bound even
    ///     if the caller passes an oversized value.
    /// - Returns: Matching rows ordered by ts ascending (oldest first) when
    ///   `limit` is nil, descending (newest first, capped) when supplied.
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    public func queryMetricsByNames(
        _ names: Set<String>,
        dropboxID: String? = nil,
        limit: Int? = nil
    ) async throws -> [MetricRow] {
        try admitIO()
        defer { gate.release() }
        guard !names.isEmpty else { return [] }

        // Filter names in storage rather than loading all metrics. The schema
        // provides (name, ts) and (dropbox_id, name, ts) indices for these predicates.
        let nameCol = Column(
            table: StatsStoreSchema.metricSamplesTable,
            name: StatsStoreSchema.nameColumn)
        let namePredicate = StoragePredicate.in(nameCol, names.map { .text($0) })

        let predicate: StoragePredicate
        if let id = dropboxID {
            let dbCol = Column(
                table: StatsStoreSchema.metricSamplesTable,
                name: StatsStoreSchema.dropboxIDColumn)
            predicate = .and([namePredicate, .eq(dbCol, .text(id))])
        } else {
            predicate = namePredicate
        }

        // When a `limit` is supplied the caller wants the most-recent rows
        // (it dedups to latest-per-key downstream), so order DESCENDING and
        // cap — this bounds an otherwise unbounded historical scan (a stats
        // store with many retained samples would otherwise materialize every
        // matching row). The supplied limit is clamped to
        // `maxMetricRowsPerNamedQuery` so the bound holds AT THE STORE: a
        // caller passing an oversized limit cannot drive unbounded work.
        // Without a limit, the ascending, unbounded read serves callers that
        // consume full history.
        let direction: OrderDirection = limit == nil ? .ascending : .descending
        // Two-sided clamp: the upper side enforces the row cap; the lower side
        // floors negatives to 0 because SQLite treats `LIMIT -1` as NO limit —
        // a negative caller value would otherwise bypass the cap entirely.
        // `limit: 0` stays "zero rows" (bounded).
        let effectiveLimit = limit.map { min(max($0, 0), Self.maxMetricRowsPerNamedQuery) }
        let rows = try await storage.rowStore.query(
            table: StatsStoreSchema.metricSamplesTable,
            where: predicate,
            orderBy: [OrderClause(column: Column(
                table: StatsStoreSchema.metricSamplesTable,
                name: StatsStoreSchema.tsColumn
            ), direction: direction)],
            limit: effectiveLimit,
            offset: nil
        )
        return rows.compactMap(MetricRow.init(storageRow:))
    }

    /// Return the single most-recent MetricRow for each (name, dropboxID) pair.
    ///
    /// Use this instead of `queryMetricsByNames(_:)` when only the latest value per
    /// (metric, consumer) is needed, e.g. the `estatesPayload()` queue stats block
    /// (8 metric names × N dropboxes yields at most 8×N rows however large the table).
    ///
    /// For each pair this method issues one query:
    ///   `WHERE name = ? AND dropbox_id = ? ORDER BY ts DESC LIMIT 1`
    /// The schema provides `idx_metric_samples_dropbox_name_ts` with those
    /// equality columns first, followed by the ordering column.
    ///
    /// Pairs with no matching rows are skipped; the result count is ≤ |names| × |dropboxIDs|.
    ///
    /// - Parameters:
    ///   - names:      The metric names to retrieve (e.g. the 8 queue.* names).
    ///   - dropboxIDs: The dropbox IDs to restrict the query to.
    /// - Returns: At most one MetricRow per (name, dropboxID) pair, in iteration order.
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    public func queryLatestMetricsByNamesAndDropboxes(
        _ names: Set<String>,
        dropboxIDs: [String]
    ) async throws -> [MetricRow] {
        try admitIO()
        defer { gate.release() }
        guard !names.isEmpty, !dropboxIDs.isEmpty else { return [] }

        let table = StatsStoreSchema.metricSamplesTable
        let nameCol = Column(table: table, name: StatsStoreSchema.nameColumn)
        let dbCol = Column(table: table, name: StatsStoreSchema.dropboxIDColumn)
        let tsCol = Column(table: table, name: StatsStoreSchema.tsColumn)

        var results: [MetricRow] = []
        results.reserveCapacity(names.count * dropboxIDs.count)

        for dropboxID in dropboxIDs {
            for name in names {
                // Compound predicate: `WHERE name = ? AND dropbox_id = ?`
                // ts-descending ORDER BY + LIMIT 1 picks the most-recent sample
                // for that pair without loading its full history.
                let predicate = StoragePredicate.and([
                    .eq(nameCol, .text(name)),
                    .eq(dbCol, .text(dropboxID)),
                ])
                let rows = try await storage.rowStore.query(
                    table: table,
                    where: predicate,
                    orderBy: [OrderClause(column: tsCol, direction: .descending)],
                    limit: 1,
                    offset: nil
                )
                if let row = rows.first, let metric = MetricRow(storageRow: row) {
                    results.append(metric)
                }
            }
        }
        return results
    }

    /// Count total metric rows without reading their content.
    ///
    /// Used by `serverPayload()` to report `totalMetrics` without a full-row decode.
    /// Delegates to `RowStore.count(table:where:)` — maps to a SQL `COUNT(*)` with
    /// no row decoding.
    ///
    /// - Returns: Total number of rows in `metric_samples`.
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    public func countMetrics() async throws -> Int {
        try admitIO()
        defer { gate.release() }
        return try await storage.rowStore.count(
            table: StatsStoreSchema.metricSamplesTable,
            where: nil
        )
    }

    /// Return per-dropbox aggregate (count + last ts) for the given IDs.
    ///
    /// For each requested `dropboxID` this method issues:
    ///   1. `COUNT(*) WHERE dropbox_id = ?` — counts that dropbox's rows without
    ///      decoding them.
    ///   2. `SELECT ts WHERE dropbox_id = ? ORDER BY ts DESC LIMIT 1` — reads
    ///      only the newest `ts` (no tags decode). The composite index orders by
    ///      `(dropbox_id, name, ts)`, not by `(dropbox_id, ts)` across names.
    ///
    /// A dropbox with zero metric rows is still returned (metricCount=0, lastMetricTs=nil)
    /// so callers never need to handle a missing entry.
    ///
    /// - Parameter forDropboxIDs: The dropbox IDs to aggregate. May be empty (returns []).
    /// - Returns: One `DropboxMetricAggregate` per requested ID, in input order.
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    public func queryMetricAggregatesByDropbox(
        forDropboxIDs dropboxIDs: [String]
    ) async throws -> [DropboxMetricAggregate] {
        try admitIO()
        defer { gate.release() }
        guard !dropboxIDs.isEmpty else { return [] }

        var results: [DropboxMetricAggregate] = []
        results.reserveCapacity(dropboxIDs.count)

        let table = StatsStoreSchema.metricSamplesTable
        let dbCol = Column(table: table, name: StatsStoreSchema.dropboxIDColumn)
        let tsCol = Column(table: table, name: StatsStoreSchema.tsColumn)

        for id in dropboxIDs {
            let predicate = StoragePredicate.eq(dbCol, .text(id))

            let count = try await storage.rowStore.count(table: table, where: predicate)

            // Reads only `ts`, skipping tags/name/value. SQLite and InMemory
            // return `.timestamp`; `.text` is accepted defensively.
            var lastTs: String? = nil
            if count > 0 {
                let rows = try await storage.rowStore.query(
                    table: table,
                    where: predicate,
                    orderBy: [OrderClause(column: tsCol, direction: .descending)],
                    limit: 1,
                    offset: nil,
                    columns: [StatsStoreSchema.tsColumn]
                )
                if let row = rows.first, let cell = row[StatsStoreSchema.tsColumn] {
                    switch cell {
                    case .text(let s):
                        lastTs = s
                    case .timestamp(let d):
                        lastTs = ISO8601.string(from: d)
                    default:
                        lastTs = nil
                    }
                }
            }

            results.append(DropboxMetricAggregate(
                dropboxID: id,
                metricCount: count,
                lastMetricTs: lastTs
            ))
        }
        return results
    }

    /// Query event samples, optionally filtering by dropbox.
    ///
    /// Returns rows ordered by `ts` ascending (oldest first).
    ///
    /// - Parameter dropboxID: If non-nil, only rows from this dropbox are returned.
    /// - Returns: Array of `EventRow` structs.
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    public func queryEvents(dropboxID: String? = nil) async throws -> [EventRow] {
        try admitIO()
        defer { gate.release() }
        let predicate: StoragePredicate? = dropboxID.map { id in
            .eq(Column(table: StatsStoreSchema.eventSamplesTable,
                       name: StatsStoreSchema.dropboxIDColumn), .text(id))
        }
        let rows = try await storage.rowStore.query(
            table: StatsStoreSchema.eventSamplesTable,
            where: predicate,
            orderBy: [OrderClause(column: Column(
                table: StatsStoreSchema.eventSamplesTable,
                name: StatsStoreSchema.tsColumn
            ), direction: .ascending)],
            limit: nil,
            offset: nil
        )
        return rows.compactMap(EventRow.init(storageRow:))
    }

    // MARK: - Retention

    // Retention deletes the whole clamp-ceiling second, including timestamps
    // produced by interpreting epoch milliseconds as seconds. Matching only
    // .999Z would miss other fractions such as .000Z or .500Z. Fixed-width
    // ISO-8601 TEXT sorts chronologically, so this floor covers every ceiling
    // representation.
    private static let retentionCeilingSecondFloor =
        Date(timeIntervalSince1970: 253_402_300_799)

    /// Delete metric samples before `cutoff` and all samples in the clamp-ceiling
    /// second (`9999-12-31T23:59:59Z`), regardless of `cutoff`.
    ///
    /// The caller supplies the cutoff — no `Date()` call inside this engine.
    /// The manager calls this on its retention schedule, passing a cutoff it
    /// computes as its supplied `now` minus the effective retention window.
    ///
    /// After deletion, the "retention_cutoff" control row is updated to record
    /// the cutoff timestamp so the dashboard can display when the last roll-off ran.
    ///
    /// - Parameters:
    ///   - cutoff:    Delete rows before this timestamp, plus all ceiling-second rows.
    ///   - now:       The caller's current time. Has no effect: this method does not read it.
    /// - Returns: Number of rows deleted, including ceiling-second rows.
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    @discardableResult
    public func deleteMetricsBefore(cutoff: Date, now: Date) async throws -> Int {
        try admitIO()
        defer { gate.release() }
        let ts = Column(table: StatsStoreSchema.metricSamplesTable,
                        name: StatsStoreSchema.tsColumn)
        let deleted = try await storage.rowStore.delete(
            table: StatsStoreSchema.metricSamplesTable,
            where: .or([
                .lt(ts, .timestamp(cutoff)),
                .gte(ts, .timestamp(Self.retentionCeilingSecondFloor)),
            ])
        )
        try await recordRetentionCutoff(cutoff, now: now)
        return deleted
    }

    /// Delete event samples before `cutoff` and all samples in the clamp-ceiling
    /// second (`9999-12-31T23:59:59Z`), regardless of `cutoff`.
    ///
    /// Same semantics as `deleteMetricsBefore(cutoff:now:)`.
    ///
    /// - Parameters:
    ///   - cutoff:    Delete rows before this timestamp, plus all ceiling-second rows.
    ///   - now:       The caller's current time. Has no effect: this method does not read it.
    /// - Returns: Number of rows deleted, including ceiling-second rows.
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure.
    @discardableResult
    public func deleteEventsBefore(cutoff: Date, now: Date) async throws -> Int {
        try admitIO()
        defer { gate.release() }
        let ts = Column(table: StatsStoreSchema.eventSamplesTable,
                        name: StatsStoreSchema.tsColumn)
        let deleted = try await storage.rowStore.delete(
            table: StatsStoreSchema.eventSamplesTable,
            where: .or([
                .lt(ts, .timestamp(cutoff)),
                .gte(ts, .timestamp(Self.retentionCeilingSecondFloor)),
            ])
        )
        try await recordRetentionCutoff(cutoff, now: now)
        return deleted
    }

    // MARK: - DB-layer health

    /// Capture a point-in-time snapshot of the store's own backend health.
    ///
    /// The manager (`moot-mgr`) calls this to report the stats store's own
    /// DB-layer health (WAL frame count, file size, page/freelist counts) in
    /// its status surface. This is the store's *own* storage — distinct from
    /// any observed estate's storage.
    ///
    /// Implemented via the backing storage's `StorageIntrospection`
    /// capability. The SQLite backend conforms directly, so a successful call
    /// returns the snapshot and a failure is thrown. The return type is optional
    /// for API stability; no branch in this method returns `nil`.
    ///
    /// - Parameter now: The timestamp to stamp on the snapshot (determinism
    ///   rule: the caller owns the clock; no `Date()` inside the store).
    /// - Returns: A `StorageStats` snapshot.
    /// - Throws: The not-open refusal
    ///   (`StorageError.backendUnavailable(reason: notOpenReason)`) when the
    ///   store is not open; otherwise `StorageError` on I/O failure while
    ///   gathering statistics.
    public func storageStats(now: Date) async throws -> StorageStats? {
        try admitIO()
        defer { gate.release() }
        // SQLiteStorage conforms to StorageIntrospection directly.
        let introspectable = storage as StorageIntrospection
        return try await introspectable.stats(now: now)
    }

    // MARK: - Internal helpers

    /// Update the "retention_cutoff" control row with the codec text of `cutoff`,
    /// clamped to years 0001–9999 like every stored timestamp, for the manager dashboard.
    private func recordRetentionCutoff(_ cutoff: Date, now: Date) async throws {
        // `now` has no effect here: this method does not read it. The cutoff, not
        // `now`, is recorded so the dashboard shows data older than X was rolled off.
        let iso = ISO8601.string(from: cutoff)
        try await storage.rowStore.upsert(
            table: StatsStoreSchema.controlTable,
            values: [
                StatsStoreSchema.keyColumn: .text(StatsStoreSchema.retentionCutoffKey),
                StatsStoreSchema.controlValueColumn: .text(iso),
            ],
            conflictColumns: [StatsStoreSchema.keyColumn]
        )
    }

    // MARK: - JSON tag encoding

    /// Encode a `[String: String]` tag map to the stored `tags` TEXT.
    ///
    /// The output bytes are the contract in OBSERVERSINK_SPEC §4.1, and the Rust
    /// port writes the same bytes:
    /// - keys are ordered by their UTF-8 bytes, compared lexicographically, so
    ///   `"A"` sorts before `"a"` and `"10"` sorts before `"9"`;
    /// - `/` is not escaped;
    /// - there is no whitespace between tokens;
    /// - the escapes are serde_json's: `\"`, `\\`, `\b`, `\f`, `\n`, `\r`, `\t`,
    ///   and `\u00XX` with lowercase hex for every other U+0000-U+001F. Every
    ///   other scalar, including U+007F and non-ASCII, is written as raw UTF-8.
    ///
    /// The encoder is hand-written because `JSONSerialization` does not produce
    /// these bytes: it escapes `/`, and its `.sortedKeys` does not order keys by
    /// UTF-8 bytes. An empty map encodes as `{}`.
    private func encodeTagsJSON(_ tags: [String: String]) -> String {
        // Each key's UTF-8 bytes are computed once, so the sort comparator does
        // not re-encode a key on every comparison.
        let entries = tags
            .map { (utf8Key: Array($0.key.utf8), key: $0.key, value: $0.value) }
            .sorted { $0.utf8Key.lexicographicallyPrecedes($1.utf8Key) }
        var out: [UInt8] = [UInt8(ascii: "{")]
        for (index, entry) in entries.enumerated() {
            if index > 0 { out.append(UInt8(ascii: ",")) }
            Self.appendJSONString(entry.key, to: &out)
            out.append(UInt8(ascii: ":"))
            Self.appendJSONString(entry.value, to: &out)
        }
        out.append(UInt8(ascii: "}"))
        // Every escape written is ASCII, and the bytes of a multi-byte sequence
        // are copied unchanged, so `out` is valid UTF-8.
        return String(decoding: out, as: UTF8.self)
    }

    /// Lowercase hex digits for the `\u00XX` escape. serde_json writes lowercase.
    private static let lowercaseHexDigits: [UInt8] = Array("0123456789abcdef".utf8)

    /// Append `string` to `out` as a quoted JSON string, using serde_json's escape set.
    ///
    /// Works on UTF-8 bytes. Every escaped byte is ASCII, and every byte of a
    /// multi-byte sequence is 0x80 or above, so no multi-byte sequence is altered.
    private static func appendJSONString(_ string: String, to out: inout [UInt8]) {
        out.append(UInt8(ascii: "\""))
        for byte in string.utf8 {
            switch byte {
            case 0x22: out += [0x5C, 0x22]  // \"
            case 0x5C: out += [0x5C, 0x5C]  // \\
            case 0x08: out += [0x5C, 0x62]  // \b
            case 0x0C: out += [0x5C, 0x66]  // \f
            case 0x0A: out += [0x5C, 0x6E]  // \n
            case 0x0D: out += [0x5C, 0x72]  // \r
            case 0x09: out += [0x5C, 0x74]  // \t
            case 0x00...0x1F:
                // The remaining control bytes take the six-byte \u00XX form.
                out += [0x5C, 0x75, 0x30, 0x30,
                        lowercaseHexDigits[Int(byte >> 4)],
                        lowercaseHexDigits[Int(byte & 0x0F)]]
            default:
                out.append(byte)
            }
        }
        out.append(UInt8(ascii: "\""))
    }
}
