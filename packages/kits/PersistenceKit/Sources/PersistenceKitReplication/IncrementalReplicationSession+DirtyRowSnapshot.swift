// IncrementalReplicationSession+DirtyRowSnapshot.swift
//
// Dirty-row snapshot helper for the incremental sync cycle.
// Over 150 lines: snapshotDirtyRows is one function, kept whole.

import Foundation
import MootProductIdentity
import PersistenceKit
import SubstrateTypes
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "PersistenceKitReplication")

extension IncrementalReplicationSession {

    // MARK: - Dirty-row snapshot helper

    /// Snapshot dirty rows and blob operations from the source into a Sendable payload.
    /// Errors during read surface immediately (fail-loud) — no row or blob is skipped.
    ///
    /// - Parameters:
    ///   - rescanTables: Tables to read in FULL because a change on them could
    ///     not be attributed to a row. Every source row is staged for upsert and
    ///     the table's source primary-key set is captured so the caller can
    ///     delete destination rows the source no longer has.
    ///   - copyAuditEvents: False for an incomplete cycle. Audit events and the
    ///     watermark move together: copying events for a cycle whose watermark
    ///     is held back would re-copy the same events on the next run, so an
    ///     incomplete cycle copies none.
    func snapshotDirtyRows(
        source: any Storage,
        dirtyKeys: [DirtyKey],
        rescanTables: [String],
        dirtyBlobs: [(key: BlobKey, event: BlobEvent, bytes: Data?)],
        tableIndex: [String: TableDeclaration],
        afterWatermark: HLC?,
        copyAuditEvents: Bool
    ) async throws -> IncrementalPayload {

        var rowOps: [RowOp] = []
        var tableRescans: [TableRescan] = []

        // Whole-table re-scan first, so per-key work on the same table can be
        // skipped below: a table being read in full already covers every row in
        // it, and re-querying those rows one at a time would be pure waste.
        let rescanSet = Set(rescanTables)
        for table in rescanTables {
            guard let tableDecl = tableIndex[table] else {
                // Table left the schema between the observer event and the
                // re-scan. Nothing to reconcile against.
                log.warning("incrementalReplication: re-scan table '\(table)' not in schema, skipping")
                continue
            }
            let generatedColumnNames = Set(tableDecl.generatedColumns.map(\.name))

            // Unbounded read: correctness first. A value-less change names no
            // row, so the only sound lower bound on what to re-read is the
            // whole table. This is why `IncrementalSyncOutcome.rescannedTables`
            // reports which tables paid that cost.
            let sourceRows = try await source.rowStore.query(
                table: table, where: nil, orderBy: [], limit: nil, offset: nil
            )

            var sourcePKEncodings: Set<String> = []
            for row in sourceRows {
                guard let pkValues = Self.extractPKValues(
                    from: row.values, columns: tableDecl.primaryKey
                ) else {
                    // A source row missing a declared PK column would make the
                    // reconciliation set incomplete, and an incomplete source
                    // set deletes destination rows that should have survived.
                    throw ReplicationError.storageFailure(
                        detail: "incremental re-scan of '\(table)': source row is missing a " +
                            "primary-key column; the re-scan set would be incomplete"
                    )
                }
                sourcePKEncodings.insert(DirtyKey(table: table, pkValues: pkValues).pkEncoded)
                let filteredValues = row.values.filter { !generatedColumnNames.contains($0.key) }
                rowOps.append(.upsert(
                    table: table,
                    primaryKey: tableDecl.primaryKey,
                    values: filteredValues
                ))
            }
            tableRescans.append(TableRescan(
                table: table,
                primaryKey: tableDecl.primaryKey,
                sourcePKEncodings: sourcePKEncodings
            ))
        }

        for key in dirtyKeys where !rescanSet.contains(key.table) {
            guard let tableDecl = tableIndex[key.table] else {
                // Table no longer in schema (schema changed under us). Skip.
                log.warning("incrementalReplication: dirty key table '\(key.table)' not in schema, skipping")
                continue
            }
            let generatedColumnNames = Set(tableDecl.generatedColumns.map(\.name))

            // Build a predicate that selects the exact row by its PK.
            let predicate = pkPredicate(for: key.pkValues, table: key.table)

            // Query the source for this specific row. At most one row will match.
            // StorageError.corruptStoredValue surfaces here if the row is corrupt —
            // the caller's throw propagates up and aborts the sync (fail-loud).
            let rows = try await source.rowStore.query(
                table: key.table,
                where: predicate,
                orderBy: [],
                limit: 1,
                offset: nil
            )

            if rows.isEmpty {
                // Row was deleted in the source between the observer event and
                // this re-scan. Issue a delete on the destination.
                let delPredicate = pkPredicate(for: key.pkValues, table: key.table)
                rowOps.append(.delete(table: key.table, predicate: delPredicate))
            } else {
                // Filter generated columns before staging for upsert.
                let filteredValues = rows[0].values.filter { !generatedColumnNames.contains($0.key) }
                rowOps.append(.upsert(
                    table: key.table,
                    primaryKey: tableDecl.primaryKey,
                    values: filteredValues
                ))
            }
        }

        // Audit events: only events with HLC strictly after the previous watermark.
        // `iterate(after:rowID:limit:)` is HLC-ordered; `after` is the exclusive
        // lower bound — the InMemoryAuditLog filters with `event.hlc > after`.
        // Events at or before the watermark were already delivered in a previous
        // sync run, so we skip them. On the first sync (afterWatermark == nil)
        // all events are fetched.
        //
        // An incomplete cycle copies none: its watermark stays where it was, so
        // copying events now would append them again on the next run.
        let auditEvents = copyAuditEvents
            ? try await source.auditLog.iterate(after: afterWatermark, rowID: nil, limit: Int.max)
            : []

        // Blob operations from the dirty blob set.
        // For `put` events the payload carries the bytes captured at observe time
        // (last-write-wins semantics). For `delete` events the bytes are nil.
        // No source re-read is needed for blobs — the change event carries the value,
        // unlike row changes which require a re-scan to get the current row state.
        var blobOps: [BlobOp] = []
        for blobChange in dirtyBlobs {
            switch blobChange.event {
            case .put:
                // bytes is non-nil for put events (see BlobDirtySet contract).
                guard let bytes = blobChange.bytes else {
                    // Defensive: a put event with nil bytes should not occur.
                    // Treat as a corruption and fail-loud.
                    throw ReplicationError.storageFailure(
                        detail: "blob put event for key '\(blobChange.key)' has nil bytes — " +
                            "observer contract violation"
                    )
                }
                blobOps.append(.put(key: blobChange.key, bytes: bytes))
            case .delete:
                blobOps.append(.delete(key: blobChange.key))
            }
        }

        return IncrementalPayload(
            rowOps: rowOps,
            tableRescans: tableRescans,
            auditEvents: auditEvents,
            blobOps: blobOps
        )
    }
}
