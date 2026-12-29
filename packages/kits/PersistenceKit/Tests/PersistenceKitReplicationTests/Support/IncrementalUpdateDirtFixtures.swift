// IncrementalUpdateDirtFixtures.swift

import Testing
import Foundation
import SQLCipher
import PersistenceKitTestSupport
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
// @testable import for dirtySet (internal) and DirtySet.accumulate/count inspection.
@testable import PersistenceKitReplication

extension IncrementalReplicationTests {
    /// Inserts one item on a fresh SQLite source, flushes it to a fresh SQLite
    /// destination, starts a session and runs `update` on the source.
    func sqliteSessionAfterUpdate(
        _ update: @Sendable (any RowStore, UUID) async throws -> Void
    ) async throws -> (SQLiteStorage, SQLiteStorage, IncrementalReplicationSession, ReplicationCursor, UUID) {
        let (source, _) = try await makeIncrementalSQLite()
        let (destination, _) = try await makeIncrementalSQLite()
        let rowID = UUID()
        _ = try await source.rowStore.insert(table: "items", values: itemRow(id: rowID, adjectiveBitmap: 0b0001))
        let cursor = try await StorageReplicator.flush(
            from: source, into: destination, schema: IncSyntheticSchema.declaration
        )
        let session = IncrementalReplicationSession.start(
            source: source, schema: IncSyntheticSchema.declaration
        )
        try await update(source.rowStore, rowID)
        #expect(await session.waitForConsumedChanges(rows: 1), "the update must be consumed")
        return (source, destination, session, cursor, rowID)
    }

    /// The ids of every `items` row at `storage`.
    func itemIDs(_ storage: SQLiteStorage) async throws -> [TypedValue?] {
        try await storage.rowStore.query(table: "items", where: nil, orderBy: [], limit: nil, offset: nil)
            .map { $0.values["id"] }
    }
}
