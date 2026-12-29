// StorageReplicator+SourceSnapshot.swift
//
// Source snapshot helper for the StorageReplicator full-snapshot path.

import Foundation
import MootProductIdentity
import PersistenceKit
import SubstrateTypes
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "PersistenceKitReplication")

extension StorageReplicator {

    // MARK: - Source snapshot helper

    /// Capture all source data into a Sendable intermediate payload.
    /// This runs entirely outside the destination transaction so there
    /// is no cross-transaction I/O overhead.
    static func snapshotSource(
        source: any Storage,
        schema: SchemaDeclaration
    ) async throws -> ReplicationPayload {

        // Row snapshot — iterate every schema-declared table.
        // Generated column names are collected per table so we can filter them
        // before staging: writing a GENERATED column to SQLite or PostgreSQL errors;
        // the destination recomputes the value from the base columns.
        var tableSnapshots: [(tableName: String, primaryKey: [String], rows: [[String: TypedValue]])] = []

        for table in schema.tables {
            let generatedColumnNames = Set(table.generatedColumns.map(\.name))
            let rows = try await source.rowStore.query(
                table: table.name,
                where: nil,      // all rows, including tombstones and append-only rows
                orderBy: [],
                limit: nil,
                offset: nil
            )
            // Filter generated columns so the upsert payload only contains base columns.
            let filtered = rows.map { row -> [String: TypedValue] in
                row.values.filter { !generatedColumnNames.contains($0.key) }
            }
            tableSnapshots.append((
                tableName: table.name,
                primaryKey: table.primaryKey,
                rows: filtered
            ))
            log.debug("replicate snapshot: \(filtered.count) rows from '\(table.name)'")
        }

        // Audit snapshot — _storagekit_audit is NOT in schema.tables.
        // Iterate all events (limit: Int.max) from the beginning of time (after: nil).
        let auditEvents = try await source.auditLog.iterate(
            after: nil,
            rowID: nil,
            limit: Int.max
        )
        log.debug("replicate snapshot: \(auditEvents.count) audit events")

        // Blob snapshot — _storagekit_blobs is NOT in schema.tables.
        // Enumerate all keys via listKeys(), then read each blob.
        // Keys are sorted for deterministic write order.
        // A nil return from get(key:) means the key was deleted between
        // listKeys() and get() — this is a TOCTOU race that cannot be
        // prevented with the current protocol (no snapshot isolation on the
        // blob store). We treat it as a transient failure and abort: fail-loud
        // discipline — a missing blob key is surfaced as an error rather than
        // silently dropped, because a destination with a partial blob set
        // cannot detect the gap itself.
        let blobKeys = try await source.blobStore.listKeys()
        var blobs: [(key: BlobKey, bytes: Data)] = []
        for key in blobKeys.sorted() {
            guard let bytes = try await source.blobStore.get(key: key) else {
                throw ReplicationError.storageFailure(
                    detail: "blob key '\(key)' was present in listKeys() but absent in get() — " +
                        "concurrent delete during snapshot; retry the flush"
                )
            }
            blobs.append((key: key, bytes: bytes))
        }
        log.debug("replicate snapshot: \(blobs.count) blobs")

        return ReplicationPayload(
            tableSnapshots: tableSnapshots,
            auditEvents: auditEvents,
            blobs: blobs
        )
    }
}
