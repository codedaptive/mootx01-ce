// StorageReplicator+FullSnapshot.swift
//
// Full-snapshot implementation of StorageReplicator.replicate(from:to:schema:).

import Foundation
import MootProductIdentity
import PersistenceKit
import SubstrateTypes
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "PersistenceKitReplication")

extension StorageReplicator {

    // MARK: - Full-snapshot implementation

    static func replicateFull(
        from source: any Storage,
        to destination: any Storage,
        schema: SchemaDeclaration
    ) async throws -> ReplicationCursor {

        // ── Step 1: Schema gate ───────────────────────────────────────
        // Both backends must be at the same per-kit schema version.
        // We check per-kit versions (not the global maximum) so that a
        // multi-kit estate gated on LocusKit version does not accidentally
        // clear when another kit's migrations advanced the global counter.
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

        // ── Step 2: Snapshot source data (before opening the destination txn) ──
        // All source reads happen before the destination transaction opens so we
        // are not holding a long-lived serializable transaction during potentially
        // slow source I/O (especially relevant for remote/SQLite sources).
        let payload = try await snapshotSource(source: source, schema: schema)

        // ── Step 3: Write destination inside a serializable transaction ──
        // A serializable transaction ensures atomicity: a crash or error
        // mid-flush leaves the destination at its prior consistent state.
        //
        // Swift 6 strict concurrency: the @Sendable transaction closure cannot
        // mutate non-Sendable captured vars. We collect results via a Sendable
        // holder type (ReplicationResult) that is assembled from the captured
        // payload (which is Sendable) and returned from the transaction block.
        let result = try await destination.transaction(isolation: .serializable) { txn in

            var rowsWritten = 0
            var maxHLC: HLC? = nil

            // 3a. Row copy: upsert each table's rows.
            // conflictColumns is the table's primaryKey — the upsert is idempotent
            // across repeated flush calls (a row with the same PK columns updates
            // in place on the second flush, writing zero new rows if nothing changed).
            for snapshot in payload.tableSnapshots {
                for rowValues in snapshot.rows {
                    // Track HLC values in row columns for watermark tracking.
                    for value in rowValues.values {
                        if case .hlc(let h) = value {
                            if let current = maxHLC {
                                if h > current { maxHLC = h }
                            } else {
                                maxHLC = h
                            }
                        }
                    }

                    _ = try await txn.rowStore.upsert(
                        table: snapshot.tableName,
                        values: rowValues,
                        conflictColumns: snapshot.primaryKey
                    )
                    rowsWritten += 1
                }
            }

            // 3b. Audit copy: append all events from _storagekit_audit.
            // appendBatch is idempotent on (eventID, hlc) — a repeated full flush
            // with the same audit events is a no-op in the audit log.
            if !payload.auditEvents.isEmpty {
                try await txn.auditLog.appendBatch(payload.auditEvents)
            }

            // Track HLC from audit events for watermark.
            for event in payload.auditEvents {
                if let current = maxHLC {
                    if event.hlc > current { maxHLC = event.hlc }
                } else {
                    maxHLC = event.hlc
                }
            }

            // 3c. Blob copy: write every blob from the snapshot into the destination.
            // put() is idempotent on key — a repeated full flush with the same blobs
            // overwrites in place, producing no duplicate keys.
            for blob in payload.blobs {
                try await txn.blobStore.put(key: blob.key, bytes: blob.bytes)
            }

            // 3d. Blob delete propagation: remove destination
            // blobs that are absent from the source snapshot. An additive-only write
            // (3c above) leaves orphaned blobs in the replica whenever source blobs
            // are deleted. A full-snapshot replication must produce a destination
            // that exactly mirrors the source — extra keys in the destination are
            // divergence.
            let sourceBlobKeySet = Set(payload.blobs.map { $0.key })
            let destinationBlobKeys = try await txn.blobStore.listKeys()
            var blobsDeleted = 0
            for key in destinationBlobKeys where !sourceBlobKeySet.contains(key) {
                try await txn.blobStore.delete(key: key)
                blobsDeleted += 1
            }
            if blobsDeleted > 0 {
                log.info("replicate: deleted \(blobsDeleted) orphaned blobs from destination")
            }

            return ReplicationResult(
                rowsWritten: rowsWritten,
                auditEventsWritten: payload.auditEvents.count,
                blobsWritten: payload.blobs.count,
                hlcWatermark: maxHLC
            )
        }

        log.info("replicate: complete — \(result.rowsWritten) rows, \(result.auditEventsWritten) audit events, \(result.blobsWritten) blobs")

        return ReplicationCursor(
            hlcWatermark: result.hlcWatermark,
            rowsWritten: result.rowsWritten,
            auditEventsWritten: result.auditEventsWritten,
            blobsWritten: result.blobsWritten
        )
    }
}
