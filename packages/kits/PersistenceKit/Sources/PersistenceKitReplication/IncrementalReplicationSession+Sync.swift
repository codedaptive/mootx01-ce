// IncrementalReplicationSession+Sync.swift
//
// Incremental sync cycle.
// Over 150 lines: sync(from:to:fromCursor:) is one function, kept whole.

import Foundation
import MootProductIdentity
import PersistenceKit
import SubstrateTypes
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "PersistenceKitReplication")

extension IncrementalReplicationSession {

    // MARK: - Sync

    /// Replicate all dirty rows to `destination`.
    ///
    /// Drains the dirty-set, reads each dirty row from `source`, and upserts
    /// (or deletes) it into `destination` inside a single serializable
    /// transaction.
    ///
    /// FAIL-LOUD: if any dirty row read encounters a StorageError (including
    /// corruptStoredValue), the error is surfaced immediately and the entire
    /// destination transaction is rolled back. No partial state is committed
    /// to the destination.
    ///
    /// RETRY-PRESERVATION: if sync aborts for any reason after the dirty-set
    /// is drained, the drained keys are restored before the error propagates.
    /// A subsequent retry will re-attempt the same rows. Keys dirtied DURING the
    /// failed run are preserved alongside the restored keys (union, no overwrite
    /// of newer dirt for the same row). This ensures no row silently escapes
    /// replication after a transient failure or a corrupt-value abort.
    ///
    /// DETERMINISTIC ORDERING: dirty keys are sorted (table, pk) before
    /// processing, so two concurrent processes syncing the same dirty-set
    /// produce the same upsert order and the result is idempotent.
    ///
    /// AUDIT EVENTS: only audit events with HLC > `fromCursor.hlcWatermark`
    /// are copied, to avoid re-sending events already in the destination. An
    /// INCOMPLETE cycle copies none at all — see the WATERMARK CONTRACT in IncrementalReplicationSession.swift.
    ///
    /// TABLE-GRANULARITY DIRT: a change that arrived without primary-key values
    /// marks its whole table for re-scan (see `DirtySet.accumulate`). Every
    /// source row in such a table is upserted, and every destination row whose
    /// primary key is absent from the source is deleted. That deletion pass is
    /// what carries a value-less delete — an expunge, a tombstone, an erasure —
    /// across to the replica.
    ///
    /// WATERMARK: advances only for a cycle that resolved every change it
    /// observed. If any observed change was unresolvable, no audit events are
    /// copied and the returned cursor carries `fromCursor`'s watermark
    /// unchanged, so the next cycle re-reads the same range. Row work that
    /// could be resolved still propagates.
    ///
    /// - Parameters:
    ///   - source: The source storage to read dirty rows from.
    ///   - destination: The storage to write dirty rows to.
    ///   - fromCursor: The watermark from the previous sync run. Only rows
    ///     dirtied since this run are replicated. Pass a zero-watermark cursor
    ///     for the first incremental sync.
    /// - Returns: An `IncrementalSyncOutcome` carrying the cursor to persist
    ///   and this cycle's resolution report.
    /// - Throws: `ReplicationError` if a storage operation fails. Any error
    ///   during dirty-row reads or destination writes surfaces immediately;
    ///   no partial commit is made.
    public func sync(
        from source: any Storage,
        to destination: any Storage,
        fromCursor: ReplicationCursor
    ) async throws -> IncrementalSyncOutcome {

        // Schema gate: both backends must be at the same schema version.
        let srcVersion = try await source.currentSchemaVersion(for: schema.kitID)
        let dstVersion = try await destination.currentSchemaVersion(for: schema.kitID)
        guard srcVersion == dstVersion && srcVersion == schema.version else {
            throw ReplicationError.schemaMismatch(
                sourceVersion: srcVersion,
                destinationVersion: dstVersion,
                sourceKitID: schema.kitID,
                destinationKitID: schema.kitID
            )
        }

        // Drain the dirty-set and blob dirty-set. Sorted for deterministic ordering.
        // RETRY-PRESERVATION: we capture the drained keys before any fallible work.
        // If any error occurs after this point we restore those keys so the next
        // retry re-attempts the same rows/blobs (see DirtySet.restore,
        // BlobDirtySet.restore). The restore is AWAITED in the catch before the
        // error rethrows — never deferred to a detached Task, which would race an
        // immediate retry (drain-before-restore) and reproduce the lost-keys bug
        // nondeterministically.
        let drained = await dirtySet.drain()
        let dirtyKeys = drained.keys
        let dirtyBlobs = await blobDirtySet.drain()

        // The early return fires ONLY when nothing at all was observed. It may
        // never stand in for "changes were observed but could not be keyed":
        // that equivalence is what would make a deletions-only cycle
        // indistinguishable from an idle one.
        if drained.isEmpty && dirtyBlobs.isEmpty {
            log.debug("incrementalReplication: no observed changes, nothing to sync")
            return IncrementalSyncOutcome(cursor: fromCursor)
        }

        // A cycle is complete when every observed change resolved to either a
        // named row or a re-scannable table. Unresolvable changes withhold the
        // watermark (see the WATERMARK CONTRACT in IncrementalReplicationSession.swift).
        let cycleResolved = drained.unresolvableTables.isEmpty
        if !cycleResolved {
            log.error(
                "incrementalReplication: cycle INCOMPLETE — unresolvable changes on \(drained.unresolvableTables.joined(separator: ", ")); audit watermark held at its incoming value and no audit events copied"
            )
        }
        log.info(
            "incrementalReplication: syncing \(dirtyKeys.count) dirty rows, \(drained.rescanTables.count) re-scan tables, \(dirtyBlobs.count) dirty blobs"
        )

        // RETRY-PRESERVATION guard: restore drained keys/blobs on any error path.
        // The restore is AWAITED before the error propagates (do/catch below),
        // never fire-and-forget: a defer-spawned Task would race an immediate
        // retry — the caller could drain an empty set before the async restore
        // landed, reproducing the lost-keys bug nondeterministically. This
        // catch-await-rethrow keeps that ordering. Keys/blobs accumulated DURING the failed run are
        // already in the dirty sets; restore uses union semantics and will not
        // overwrite newer dirt for the same row/key.
        let result: IncrementalResult
        do {

        // Build a per-table lookup so we know the primary-key columns and
        // which columns are generated (to filter before upsert).
        var tableIndex: [String: TableDeclaration] = [:]
        for table in schema.tables { tableIndex[table.name] = table }

        // Snapshot dirty rows and blob operations from the source BEFORE opening
        // the destination transaction. This mirrors the full-snapshot path: source
        // reads happen outside the destination tx to avoid holding the tx open
        // during I/O. Blob operations use the change-event payload (no re-read).
        let payload = try await snapshotDirtyRows(
            source: source,
            dirtyKeys: dirtyKeys,
            rescanTables: drained.rescanTables,
            dirtyBlobs: dirtyBlobs,
            tableIndex: tableIndex,
            afterWatermark: fromCursor.hlcWatermark,
            copyAuditEvents: cycleResolved
        )

        // Write destination inside a serializable transaction.
        // If any write fails (including on corruptStoredValue surfaced from source
        // into the payload), the transaction rolls back leaving destination intact.
        result = try await destination.transaction(isolation: .serializable) { txn in
            var rowsWritten = 0
            var deletesWritten = 0
            var maxHLC: HLC? = fromCursor.hlcWatermark

            // 1. Reconcile every wholly-dirty table: delete destination rows
            // whose primary key is absent from the source. This is the half a
            // value-less change cannot express — which rows went away. Without
            // it an expunge, tombstone, or erasure would leave the removed
            // content live at the destination.
            //
            // Same rule the full-snapshot path applies to blobs
            // (StorageReplicator §3d): keys the destination
            // holds and the source does not are divergence.
            //
            // ORDER IS DELIBERATE: this pass runs BEFORE the upserts in step 2.
            //
            // Both sides are encoded through DirtyKey, but they are READ through
            // different decoders — the source via `source.rowStore`, the
            // destination via `txn.rowStore` — and those coincide only when both
            // ends are the same backend type. The decoders in this repo do agree
            // for the primary-key column types the tests cover (verified
            // SQLite→InMemory, §10.C8), so this ordering is not fixing an
            // observed bug. It removes the DEPENDENCE on that agreement, which
            // nothing enforces.
            //
            // Why the order decides the blast radius: if a future backend pair
            // ever decoded a PK value into a different TypedValue case, every
            // destination row would look absent from the source. Deleting first
            // makes that delete-then-reinsert churn and the destination still
            // ends up matching the source exactly. Deleting AFTER the upserts
            // would instead delete the rows just written and leave the table
            // empty. Correct under both agreement and divergence is worth more
            // than correct under agreement alone.
            for rescan in payload.tableRescans {
                let destinationRows = try await txn.rowStore.query(
                    table: rescan.table,
                    where: nil,
                    orderBy: [],
                    limit: nil,
                    offset: nil
                )
                for row in destinationRows {
                    guard let pkValues = Self.extractPKValues(
                        from: row.values, columns: rescan.primaryKey
                    ) else {
                        // A destination row missing a declared PK column cannot
                        // be compared, and guessing would risk deleting a row
                        // the source still holds. Fail loud (§15).
                        throw ReplicationError.storageFailure(
                            detail: "incremental re-scan of '\(rescan.table)': destination row is " +
                                "missing a primary-key column; cannot reconcile against the source"
                        )
                    }
                    let encoded = DirtyKey(table: rescan.table, pkValues: pkValues).pkEncoded
                    guard !rescan.sourcePKEncodings.contains(encoded) else { continue }
                    // Note: on an append-only table the backend rejects DELETE
                    // by contract and this throws. That is unreachable in
                    // practice — an append-only table also rejects the UPDATE
                    // and DELETE that are the only sources of value-less
                    // changes — and a loud failure is the right answer if it
                    // ever is reached. A silent skip here would be exactly the
                    // quiet exemption this session exists to remove.
                    _ = try await txn.rowStore.delete(
                        table: rescan.table,
                        where: pkPredicate(for: pkValues, table: rescan.table)
                    )
                    deletesWritten += 1
                }
            }

            // 2. Row upserts and per-key deletes.
            for op in payload.rowOps {
                switch op {
                case .upsert(let tableName, let primaryKey, let values):
                    // Track HLC values from row columns for watermark.
                    for value in values.values {
                        if case .hlc(let h) = value {
                            if let current = maxHLC {
                                if h > current { maxHLC = h }
                            } else {
                                maxHLC = h
                            }
                        }
                    }
                    _ = try await txn.rowStore.upsert(
                        table: tableName,
                        values: values,
                        conflictColumns: primaryKey
                    )
                    rowsWritten += 1

                case .delete(let tableName, let predicate):
                    _ = try await txn.rowStore.delete(table: tableName, where: predicate)
                    deletesWritten += 1
                }
            }

            // 3. Audit events newer than the previous watermark.
            let newEvents = payload.auditEvents
            if !newEvents.isEmpty {
                try await txn.auditLog.appendBatch(newEvents)
            }
            for event in newEvents {
                if let current = maxHLC {
                    if event.hlc > current { maxHLC = event.hlc }
                } else {
                    maxHLC = event.hlc
                }
            }

            // 4. Blob puts and deletes from the dirty blob set.
            // put() is idempotent on key; delete() is a no-op if the key is absent.
            var blobPutsWritten = 0
            var blobDeletesWritten = 0
            for blobOp in payload.blobOps {
                switch blobOp {
                case .put(let key, let bytes):
                    try await txn.blobStore.put(key: key, bytes: bytes)
                    blobPutsWritten += 1
                case .delete(let key):
                    try await txn.blobStore.delete(key: key)
                    blobDeletesWritten += 1
                }
            }

            log.info(
                "incrementalReplication: committed \(rowsWritten) upserts, \(deletesWritten) deletes, \(newEvents.count) audit events, \(blobPutsWritten) blob puts, \(blobDeletesWritten) blob deletes"
            )

            return IncrementalResult(
                rowsWritten: rowsWritten,
                deletesWritten: deletesWritten,
                auditEventsWritten: newEvents.count,
                blobOpsWritten: blobPutsWritten + blobDeletesWritten,
                hlcWatermark: maxHLC
            )
        }

        // Transaction committed successfully — the catch below never fires past
        // this point, so the drained keys/blobs are consumed for good.
        } catch {
            await dirtySet.restore(drained)
            await blobDirtySet.restore(dirtyBlobs)
            throw error
        }

        // WATERMARK GATE: an incomplete cycle keeps the incoming watermark.
        // `result.hlcWatermark` starts at `fromCursor.hlcWatermark` and only
        // ever grows, so pinning it back here is the whole of the gate.
        let watermark = cycleResolved ? result.hlcWatermark : fromCursor.hlcWatermark

        return IncrementalSyncOutcome(
            cursor: ReplicationCursor(
                hlcWatermark: watermark,
                rowsWritten: result.rowsWritten + result.deletesWritten,
                auditEventsWritten: result.auditEventsWritten,
                blobsWritten: result.blobOpsWritten
            ),
            rescannedTables: drained.rescanTables,
            unresolvedTables: drained.unresolvableTables
        )
    }
}
