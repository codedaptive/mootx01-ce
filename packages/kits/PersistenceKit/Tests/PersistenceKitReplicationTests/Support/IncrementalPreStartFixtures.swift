// IncrementalPreStartFixtures.swift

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
    func checkPreStartChangeOnSQLite(flushBeforeStart: Bool) async throws {
        // R=256: on a source that missed pre-start changes the first miss came at round 96 (with flush) and 21 (without), so 256 keeps margin over a single observed sample.
        let rounds = 256
        for round in 1...rounds {
            let (source, _) = try await makeIncrementalSQLite()
            let (destination, _) = try await makeIncrementalSQLite()
            do {
                let rowID = UUID()
                _ = try await source.rowStore.insert(
                    table: "items", values: itemRow(id: rowID, adjectiveBitmap: 0b0001)
                )
                if flushBeforeStart {
                    let cursor = try await StorageReplicator.flush(
                        from: source, into: destination, schema: IncSyntheticSchema.declaration
                    )
                    try #require(cursor.rowsWritten == 1, "round \(round) of \(rounds)")
                }
                let session = IncrementalReplicationSession.start(
                    source: source, schema: IncSyntheticSchema.declaration
                )
                // A key rewrite is table dirt, so any dirty key is the pre-start insert's.
                let updated = try await source.rowStore.update(
                    table: "items",
                    values: ["id": .uuid(UUID())],
                    where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
                )
                try #require(updated == 1, "round \(round) of \(rounds)")
                #expect(await session.waitForConsumedChanges(rows: 1), "the emitted observer changes must be consumed")
                try #require(
                    await session.dirtySet.pendingRescanTables() == ["items"],
                    "round \(round) of \(rounds): the post-start key-rewriting update must arrive"
                )
                let dirtyCount = await session.dirtySet.count()
                var dirtyKeys: [DirtyKey] = []
                if dirtyCount != 0 {
                    dirtyKeys = await session.dirtySet.drain().keys
                }
                #expect(
                    dirtyCount == 0,
                    "round \(round) of \(rounds), flushBeforeStart=\(flushBeforeStart): dirty keys \(dirtyKeys.map { "\($0.table):\($0.pkEncoded)" }); pre-start insert row \(rowID)"
                )
                if dirtyCount != 0 {
                    await source.close()
                    await destination.close()
                    return
                }
            } catch {
                await source.close()
                await destination.close()
                throw error
            }
            await source.close()
            await destination.close()
        }
    }
}
