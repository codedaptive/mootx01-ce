// GeniusLocusKit+flush.swift
//
// Flushes an open in-memory estate to a durable backend; the hydrate sequence
// is described in GeniusLocusKit+openInMemory.swift.

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitReplication
import SubstrateTypes

public extension GeniusLocusKit {

    // MARK: - Flush convenience

    /// Flush an open in-memory estate to a durable backend.
    ///
    /// Mirrors `open(inMemory:owner:hydrateFrom:now:)`: opens the current layout
    /// on both stores (`GeniusLocusKitSchema.openEstateLayout(on:)`) so the
    /// replication schema gate passes, then calls `StorageReplicator.flush`
    /// with `GeniusLocusKitSchema.replicationDeclaration` as its table list.
    ///
    /// - Parameters:
    ///   - inMemory: The in-memory storage backing an already-open estate.
    ///   - durable:  The durable storage to flush into (e.g. SQLite). May be
    ///               empty (first flush) or contain a prior snapshot (re-flush).
    /// - Returns: `ReplicationCursor` with row counts and HLC watermark.
    /// - Throws: `EstateFormatError.migrationRequired` if a store already holding an
    ///   estate has a component whose ledger row is missing or old;
    ///   `ReplicationError` if the schema gate fails or a storage error occurs.
    func flush(
        from inMemory: any Storage,
        into durable: any Storage
    ) async throws -> ReplicationCursor {
        try await GeniusLocusKitSchema.openEstateLayout(on: inMemory)
        try await GeniusLocusKitSchema.openEstateLayout(on: durable)

        let cursor = try await StorageReplicator.flush(
            from: inMemory, into: durable, schema: GeniusLocusKitSchema.replicationDeclaration)
        GLKLog.kit.info("flush: rows=\(cursor.rowsWritten) auditEvents=\(cursor.auditEventsWritten)")
        return cursor
    }
}
