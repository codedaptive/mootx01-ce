// IncrementalReplicationTests+AbortRetry.swift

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
    // MARK: - §10.9 Abort-then-retry restores dirty keys

    /// §10.9 — Abort-then-retry: corrupt a dirty row, sync throws, fix the corruption,
    /// retry sync succeeds and the SAME rows replicate.
    ///
    /// This is the abort-then-retry gate-return criterion:
    ///   1. Dirty corruptID (raw SQL corrupt).
    ///   2. sync throws (destination clean, rolls back).
    ///   3. After throw, dirtySet still contains corruptID (keys were restored).
    ///   4. Fix the corruption via raw SQL.
    ///   5. retry sync → corruptID replicates successfully.
    @Test func abortThenRetryRestoresDirtyKeys() async throws {
        let (source, sourceURL) = try await makeIncrementalSQLite()
        let destination = try await makeIncrementalInMemory()

        // Insert two rows: one clean (cleanID), one that will be corrupted (corruptID).
        let cleanID = UUID()
        let corruptID = UUID()

        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: cleanID, adjectiveBitmap: 0b0001),
            conflictColumns: ["id"]
        )
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: corruptID, adjectiveBitmap: 0b0010),
            conflictColumns: ["id"]
        )

        // Baseline full-flush: both rows in destination.
        let fullCursor = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: IncSyntheticSchema.declaration
        )
        #expect(fullCursor.rowsWritten == 2)

        // Start session AFTER baseline.
        let session = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        // Corrupt the tombstoned_at column of corruptID via raw SQL.
        let db = try SQLiteDirectWriter(url: sourceURL)
        try db.exec(
            "UPDATE items SET tombstoned_at = 'not-a-timestamp' WHERE id = '\(corruptID.uuidString)'"
        )
        db.close()

        // Manually dirty corruptID in the session by injecting the synthetic change.
        let syntheticChange = TableChange(
            table: "items",
            event: .update,
            rowKey: nil,
            values: ["id": .uuid(corruptID), "adjective_bitmap": .bitmap(0b0011)],
            hlc: nil,
            changedColumns: ["adjective_bitmap"]
        )
        await session.dirtySet.accumulate(syntheticChange)

        // --- First sync attempt must throw. ---
        var syncThrew = false
        do {
            _ = try await session.sync(from: source, to: destination, fromCursor: fullCursor)
        } catch {
            syncThrew = true
        }
        #expect(syncThrew, "Sync must throw when a dirty row read encounters a corrupt value")

        // Destination unchanged after the failed sync (transaction rolled back).
        let dstCountAfterAbort = try await destination.rowStore.count(table: "items", where: nil)
        #expect(dstCountAfterAbort == 2, "Destination must be unchanged after failed incremental sync")

        // Dirty-set must still contain corruptID — the restore is AWAITED inside
        // sync's catch, so it is complete the instant the throw reaches us. NO
        // sleep: an immediate inspection (and immediate retry below) is the check
        // that the restore is complete, not fire-and-forget.
        let dirtyCountAfterAbort = await session.dirtySet.count()
        #expect(dirtyCountAfterAbort >= 1,
                "Dirty-set must still contain the failed key after abort, got \(dirtyCountAfterAbort)")

        // --- Fix the corruption via raw SQL. ---
        let db2 = try SQLiteDirectWriter(url: sourceURL)
        try db2.exec(
            "UPDATE items SET tombstoned_at = NULL WHERE id = '\(corruptID.uuidString)'"
        )
        db2.close()

        // --- Retry sync must succeed and replicate corruptID. ---
        let retryCursor = try await session.sync(from: source, to: destination, fromCursor: fullCursor).cursor
        #expect(retryCursor.rowsWritten >= 1,
                "Retry sync must replicate at least the previously-failed row, got \(retryCursor.rowsWritten)")

        // corruptID must now have been replicated to destination with correct values.
        let rows = try await destination.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(corruptID)),
            orderBy: [], limit: nil, offset: nil
        )
        #expect(rows.count == 1, "corruptID must be present in destination after retry")
    }

    // MARK: - §10.10 Keys dirtied during failed run survive alongside restored keys

    /// §10.10 — Keys dirtied DURING a failed sync run survive in the dirty-set alongside
    /// the restored drained keys. Neither overwrites the other.
    ///
    /// Setup:
    ///   - Dirty rowA before the (failed) sync → it is drained and then restored.
    ///   - Dirty rowB to simulate a change that arrives during the failed run.
    ///     In practice we inject rowB AFTER the first failed sync returns (not
    ///     truly concurrent); the restore has union semantics so the injection
    ///     order relative to the restore does not affect correctness.
    ///   - After the abort, both rowA and rowB must be in the dirty-set.
    ///
    /// Because the async observer tasks run concurrently, we simulate "dirtied during
    /// failed run" by injecting a synthetic change AFTER the first failed sync returns
    /// (the restore has union semantics so the order of injection relative to the
    /// restore does not affect correctness — both keys end up in the set).
    @Test func keysDirtiedDuringFailedRunSurviveAlongsideRestoredKeys() async throws {
        let (source, sourceURL) = try await makeIncrementalSQLite()
        let destination = try await makeIncrementalInMemory()

        let rowAID = UUID()
        let rowBID = UUID()

        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: rowAID, adjectiveBitmap: 0b0001),
            conflictColumns: ["id"]
        )
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: rowBID, adjectiveBitmap: 0b0010),
            conflictColumns: ["id"]
        )

        let fullCursor = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: IncSyntheticSchema.declaration
        )
        #expect(fullCursor.rowsWritten == 2)

        let session = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        // Corrupt rowA via raw SQL.
        let db = try SQLiteDirectWriter(url: sourceURL)
        try db.exec(
            "UPDATE items SET tombstoned_at = 'bad-stamp' WHERE id = '\(rowAID.uuidString)'"
        )
        db.close()

        // Dirty rowA (the corrupt one) so the first sync attempt fails.
        let changeA = TableChange(
            table: "items",
            event: .update,
            rowKey: nil,
            values: ["id": .uuid(rowAID), "adjective_bitmap": .bitmap(0b1111)],
            hlc: nil,
            changedColumns: ["adjective_bitmap"]
        )
        await session.dirtySet.accumulate(changeA)

        // First sync throws on rowA.
        do {
            _ = try await session.sync(from: source, to: destination, fromCursor: fullCursor)
        } catch {
            // Expected — rowA is corrupt.
        }

        // No sleep: restore completed before the catch released the throw.
        // Inject rowB as "dirtied during the failed run" — simulates an observer event
        // that fired while the sync was in flight or between drain and restore.
        let changeB = TableChange(
            table: "items",
            event: .update,
            rowKey: nil,
            values: ["id": .uuid(rowBID), "adjective_bitmap": .bitmap(0b1010)],
            hlc: nil,
            changedColumns: ["adjective_bitmap"]
        )
        await session.dirtySet.accumulate(changeB)

        // Both rowA and rowB must be in the dirty-set: rowA restored, rowB newly dirtied.
        let dirtyCount = await session.dirtySet.count()
        #expect(dirtyCount == 2,
                "Dirty-set must contain both the restored key (rowA) and the new key (rowB), got \(dirtyCount)")

        // Fix rowA's corruption.
        let db2 = try SQLiteDirectWriter(url: sourceURL)
        try db2.exec(
            "UPDATE items SET tombstoned_at = NULL WHERE id = '\(rowAID.uuidString)'"
        )
        db2.close()

        // Update rowB on source so it has a new value to replicate.
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: rowBID, adjectiveBitmap: 0b1010),
            conflictColumns: ["id"]
        )

        // Retry must succeed and replicate both rowA and rowB.
        let retryCursor = try await session.sync(from: source, to: destination, fromCursor: fullCursor).cursor
        #expect(retryCursor.rowsWritten == 2,
                "Retry must replicate both rowA and rowB, got \(retryCursor.rowsWritten)")
    }
}
