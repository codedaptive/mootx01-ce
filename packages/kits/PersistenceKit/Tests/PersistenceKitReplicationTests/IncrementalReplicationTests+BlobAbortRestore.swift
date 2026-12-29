// IncrementalReplicationTests+BlobAbortRestore.swift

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
    // MARK: - §10.B5 Real-abort restores dirty blob keys (SQLite)

    /// §10.B5 — A real sync failure (corrupt row) AFTER blob ops are drained from the
    /// BlobDirtySet restores both the row dirty-set and the blob dirty-set before
    /// rethrowing. A subsequent retry replicates the same blob ops.
    ///
    /// This is the mirror of the row-side §10.9 abort-then-retry test (abortThenRetryRestoresDirtyKeys).
    /// It proves the REAL restore path: the blob accumulator is drained before any fallible
    /// work; if the sync aborts (here: a corrupt row causes snapshotDirtyRows to throw), the
    /// drained blob ops are restored in the same catch that restores the row dirty-set, BEFORE
    /// the error is rethrown. The retry picks up both the row and the blob from the restored sets.
    @Test func realAbortRestoresDirtyBlobsAlongsideRows() async throws {
        let (source, sourceURL) = try await makeIncrementalSQLite()
        let destination = try await makeIncrementalInMemory()

        // Insert a row that will be corrupted after the session starts.
        let corruptID = UUID()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: corruptID, adjectiveBitmap: 0b0001),
            conflictColumns: ["id"]
        )

        // Full-flush baseline — destination gets the clean row.
        let fullCursor = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: IncSyntheticSchema.declaration
        )
        #expect(fullCursor.rowsWritten == 1)

        // Start session AFTER baseline — blob and row observers are now live.
        let session = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        // Put a blob on source — SQLite backend emits the event to blobDirtySet.
        let blobKey = "real-abort-blob"
        let blobBytes = Data([0xAA, 0xBB, 0xCC, 0xDD])
        try await source.blobStore.put(key: blobKey, bytes: blobBytes)

        // Wait for consumption of the blob event.
        #expect(await session.waitForConsumedChanges(blobs: 1), "the emitted observer changes must be consumed")

        let blobCountBeforeAbort = await session.blobDirtySet.count()
        #expect(blobCountBeforeAbort >= 1,
                "BlobDirtySet must have the put event before the abort (got \(blobCountBeforeAbort))")

        // Corrupt the row via raw SQL so the re-scan throws.
        let db = try SQLiteDirectWriter(url: sourceURL)
        try db.exec(
            "UPDATE items SET tombstoned_at = 'bad-date' WHERE id = '\(corruptID.uuidString)'"
        )
        db.close()

        // Dirty the corrupt row via a synthetic change so sync picks it up.
        let syntheticChange = TableChange(
            table: "items",
            event: .update,
            rowKey: nil,
            values: ["id": .uuid(corruptID), "adjective_bitmap": .bitmap(0b1111)],
            hlc: nil,
            changedColumns: ["adjective_bitmap"]
        )
        await session.dirtySet.accumulate(syntheticChange)

        // --- First sync must throw on the corrupt row. ---
        // The sync path is: drain blobDirtySet → drain dirtySet → snapshotDirtyRows (throws here)
        // → catch → restore(dirtyKeys) AND restore(dirtyBlobs) → rethrow.
        var syncThrew = false
        do {
            _ = try await session.sync(from: source, to: destination, fromCursor: fullCursor)
        } catch {
            syncThrew = true
        }
        #expect(syncThrew, "Sync must throw when the dirty row read encounters a corrupt value")

        // Destination must be unchanged (transaction rolled back).
        let dstCountAfterAbort = try await destination.rowStore.count(table: "items", where: nil)
        #expect(dstCountAfterAbort == 1, "Destination must be unchanged after the failed sync")

        let blobAfterAbort = try await destination.blobStore.get(key: blobKey)
        #expect(blobAfterAbort == nil, "Blob must not be in destination after the failed sync")

        // Blob dirty-set must have been restored — the blob op was drained and then
        // restored in the same catch that restored the row dirty-set. No sleep: the
        // restore is AWAITED inside sync before the throw reaches us.
        let blobCountAfterAbort = await session.blobDirtySet.count()
        // RETRY-PRESERVATION: blobs and rows are restored in the same catch, atomically.
        // If this count is 0 the restore contract is broken — retry would silently drop blobs.
        #expect(blobCountAfterAbort >= 1,
                "BlobDirtySet must be restored after abort; retry-preservation contract requires blobs and rows restored together (got \(blobCountAfterAbort))")

        // Row dirty-set must also still contain the corrupt key.
        let rowCountAfterAbort = await session.dirtySet.count()
        #expect(rowCountAfterAbort >= 1,
                "Row dirty-set must be restored after abort (got \(rowCountAfterAbort))")

        // Fix the corruption.
        let db2 = try SQLiteDirectWriter(url: sourceURL)
        try db2.exec(
            "UPDATE items SET tombstoned_at = NULL WHERE id = '\(corruptID.uuidString)'"
        )
        db2.close()

        // --- Retry sync must succeed and replicate BOTH the row and the blob. ---
        let retryCursor = try await session.sync(from: source, to: destination, fromCursor: fullCursor).cursor
        #expect(retryCursor.rowsWritten >= 1,
                "Retry must replicate the previously-failed row (got \(retryCursor.rowsWritten))")
        #expect(retryCursor.blobsWritten >= 1,
                "Retry must replicate the blob that was drained-then-restored (got \(retryCursor.blobsWritten))")

        // Verify the blob is now at destination, byte-identical.
        let blobAfterRetry = try await destination.blobStore.get(key: blobKey)
        #expect(blobAfterRetry == blobBytes,
                "Blob must be byte-identical at destination after retry sync")
    }

    /// §10.B3 — Abort-then-retry restores dirty blob keys: blob appears after retry.
    ///
    /// Simulates a failed sync by manually draining and restoring the blob dirty-set,
    /// then verifying a clean sync propagates the blob.
    @Test func abortThenRetryRestoresDirtyBlobKeys() async throws {
        let source = try await makeIncrementalInMemory()
        let destination = try await makeIncrementalInMemory()

        let session = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        // Put a blob on source.
        let blobKey = "retry-blob"
        let blobBytes = Data([0xAB, 0xCD, 0xEF])
        try await source.blobStore.put(key: blobKey, bytes: blobBytes)

        // Insert a row to make dirty-set non-empty.
        let rowID = UUID()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: rowID),
            conflictColumns: ["id"]
        )

        #expect(await session.waitForConsumedChanges(rows: 1, blobs: 1), "the emitted observer changes must be consumed")

        // Drain the blob dirty-set, simulating a failed sync drain.
        let drained = await session.blobDirtySet.drain()
        #expect(drained.count >= 1, "Blob dirty-set must contain the put event")

        // Verify blob is absent from destination (sync hasn't run).
        let beforeRetry = try await destination.blobStore.get(key: blobKey)
        #expect(beforeRetry == nil, "Blob must not be in destination before sync")

        // Restore the drained blobs (simulates retry-preservation).
        await session.blobDirtySet.restore(drained)
        let countAfterRestore = await session.blobDirtySet.count()
        #expect(countAfterRestore >= 1, "Blob dirty-set must still contain the key after restore")

        // Clean sync — blob must propagate.
        let zeroCursor = ReplicationCursor(hlcWatermark: nil, rowsWritten: 0, auditEventsWritten: 0)
        let cursor = try await session.sync(from: source, to: destination, fromCursor: zeroCursor).cursor
        #expect(cursor.blobsWritten >= 1, "Retry sync must replicate the blob")

        let afterRetry = try await destination.blobStore.get(key: blobKey)
        #expect(afterRetry == blobBytes, "Blob must be byte-identical at destination after retry sync")
    }
}
