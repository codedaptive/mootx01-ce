// IncrementalReplicationTests+CorruptAbortAndScope.swift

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
    // MARK: - §10.4 Corrupt-value abort

    /// §10.4 — Corrupt a dirty row's non-PK column via raw SQL → sync throws, no partial commit.
    ///
    /// We corrupt the `tombstoned_at` column (a non-PK timestamp column) by writing
    /// a non-ISO8601 string. The row is found by PK, but parsing the corrupt timestamp
    /// fires StorageError.corruptStoredValue, which aborts the sync. (The
    /// `adjective_bitmap` bitmap column is not used because the bitmap type tolerates
    /// SQLITE_TEXT without throwing — only UUID and timestamp columns enforce the
    /// parse-or-throw contract in readColumn.)
    ///
    /// The destination transaction rolls back, leaving it in its last clean state.
    @Test func corruptValueAbortsSyncWithNoPartialCommit() async throws {
        let (source, sourceURL) = try await makeIncrementalSQLite()
        let destination = try await makeIncrementalInMemory()

        // Insert two rows: one clean, one that will be corrupted.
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

        // Corrupt the tombstoned_at column of corruptID row via raw SQLite.
        // Write a non-ISO8601 string into a timestamp column. PersistenceKit reads
        // timestamp columns as SQLITE_TEXT and parses them as ISO-8601; a
        // non-parseable value fires StorageError.corruptStoredValue.
        // (We use tombstoned_at rather than adjective_bitmap because the bitmap
        //  type reads SQLITE_TEXT as .text without throwing — only UUID and timestamp
        //  columns enforce the parse-or-throw contract in readColumn.)
        let db = try SQLiteDirectWriter(url: sourceURL)
        // UUIDs are stored uppercase in the kit (UUID.uuidString is uppercase).
        // Use UPPER() to match case-insensitively, or use the uppercase form directly.
        try db.exec(
            "UPDATE items SET tombstoned_at = 'not-a-timestamp' WHERE id = '\(corruptID.uuidString)'"
        )
        db.close()

        // Manually dirty the corruptID row in the session's dirty-set by synthesising
        // the TableChange that an observer would have emitted for an update on that row.
        // This bypasses the observer (which didn't see the raw SQL write) and directly
        // marks the row for re-scan, which is exactly the scenario we want to test.
        let syntheticChange = TableChange(
            table: "items",
            event: .update,
            rowKey: nil,
            values: ["id": .uuid(corruptID), "adjective_bitmap": .bitmap(0b0011)],
            hlc: nil
        )
        await session.dirtySet.accumulate(syntheticChange)

        // Sync must throw because re-scanning the corrupt row produces a decode error.
        var syncThrew = false
        do {
            _ = try await session.sync(from: source, to: destination, fromCursor: fullCursor)
        } catch {
            // The error is StorageError.corruptStoredValue or a wrapped ReplicationError.
            syncThrew = true
        }
        #expect(syncThrew, "Sync must throw when a dirty row read encounters a corrupt value")

        // Destination must still have exactly 2 rows — the transaction rolled back.
        let dstCountAfter = try await destination.rowStore.count(table: "items", where: nil)
        #expect(dstCountAfter == 2, "Destination must be unchanged after failed incremental sync")
    }

    // MARK: - §10.5 Full-snapshot path unchanged

    /// §10.5 — Full snapshot still works alongside an active incremental session.
    @Test func fullSnapshotPathUnchangedBesideSession() async throws {
        let source = try await makeIncrementalInMemory()
        let destination = try await makeIncrementalInMemory()

        // Start session first (will accumulate the inserts below).
        let session = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        // Insert 5 rows.
        for _ in 0..<5 {
            _ = try await source.rowStore.upsert(
                table: "items",
                values: itemRow(),
                conflictColumns: ["id"]
            )
        }

        // Full flush — independent of session, copies all 5 rows.
        let fullCursor = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: IncSyntheticSchema.declaration
        )
        #expect(fullCursor.rowsWritten == 5)

        let dstCountAfterFull = try await destination.rowStore.count(table: "items", where: nil)
        #expect(dstCountAfterFull == 5)

        // Subsequent full flush is idempotent (no duplicates).
        let fullCursor2 = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: IncSyntheticSchema.declaration
        )
        #expect(fullCursor2.rowsWritten == 5)
        let dstCountAfterFull2 = try await destination.rowStore.count(table: "items", where: nil)
        #expect(dstCountAfterFull2 == 5, "Second full flush must not duplicate rows")

        // Session still usable after full flush.
        let _ = session
    }

    // MARK: - §10.6 Empty dirty-set returns cursor unchanged

    /// §10.6 — When the dirty-set is empty, sync returns the fromCursor unchanged.
    @Test func emptyDirtySetReturnsCursorUnchanged() async throws {
        let source = try await makeIncrementalInMemory()
        let destination = try await makeIncrementalInMemory()

        let session = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        let hlc = HLC(physicalTime: 42_000, logicalCount: 7, nodeID: 3)
        let inputCursor = ReplicationCursor(hlcWatermark: hlc, rowsWritten: 17, auditEventsWritten: 5)

        // No writes → empty dirty-set.
        let outputCursor = try await session.sync(from: source, to: destination, fromCursor: inputCursor).cursor

        #expect(outputCursor.hlcWatermark == hlc, "Empty sync must return the input watermark")
        #expect(outputCursor.rowsWritten == 17, "Empty sync must return the input rowsWritten")
        #expect(outputCursor.auditEventsWritten == 5, "Empty sync must return the input auditEventsWritten")
    }

    // MARK: - §10.7 Session observes multiple tables

    /// §10.7 — Session subscribes to all schema-declared tables, accumulating dirty keys
    /// from each one independently.
    @Test func sessionObservesMultipleTables() async throws {
        let source = try await makeIncrementalInMemory()
        let destination = try await makeIncrementalInMemory()

        let session = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        // Insert one item row (items table) and one event row (events table).
        let itemID = UUID()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: itemID),
            conflictColumns: ["id"]
        )

        let topicID = UUID()
        let hlc = HLC(physicalTime: 5_000, logicalCount: 0, nodeID: 1)
        _ = try await source.rowStore.upsert(
            table: "events",
            values: incrementalEventRow(topicID: topicID, seq: 1, hlc: hlc),
            conflictColumns: ["topic_id", "seq"]
        )

        // Wait for consumption of both table events.
        #expect(await session.waitForConsumedChanges(rows: 2), "the emitted observer changes must be consumed")

        let dirtyCount = await session.dirtySet.count()
        // Both tables should have contributed a dirty key.
        #expect(dirtyCount == 2, "Session should have 2 dirty keys: 1 item + 1 event, got \(dirtyCount)")

        let zeroCursor = ReplicationCursor(hlcWatermark: nil, rowsWritten: 0, auditEventsWritten: 0)
        let cursor = try await session.sync(from: source, to: destination, fromCursor: zeroCursor).cursor
        #expect(cursor.rowsWritten == 2, "Sync should write one item row and one event row")

        let dstItemCount = try await destination.rowStore.count(table: "items", where: nil)
        let dstEventCount = try await destination.rowStore.count(table: "events", where: nil)
        #expect(dstItemCount == 1)
        #expect(dstEventCount == 1)
    }

    // MARK: - §10.8 Audit event delta

    /// §10.8 — Only audit events after the watermark are sent on incremental sync.
    ///
    /// iterate(after:) is an exclusive lower bound: events with HLC > watermark.
    /// Events at or below the watermark were delivered in a previous sync.
    @Test func auditEventDeltaOnlyNewEventsAfterWatermark() async throws {
        let source = try await makeIncrementalInMemory()
        let destination = try await makeIncrementalInMemory()
        let estateID = source.configuration.estateID

        // Append 2 audit events and insert a row; full-flush as baseline.
        let event1 = makeIncrementalAuditEvent(estateID: estateID, rowID: UUID(), physicalTime: 1_000)
        let event2 = makeIncrementalAuditEvent(estateID: estateID, rowID: UUID(), physicalTime: 2_000)
        try await source.auditLog.appendBatch([event1, event2])

        let id1 = UUID()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: id1),
            conflictColumns: ["id"]
        )

        let fullCursor = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: IncSyntheticSchema.declaration
        )
        let dstAuditAfterFull = try await destination.auditLog.count()
        #expect(dstAuditAfterFull == 2, "Baseline flush should deliver both initial audit events")

        // Start incremental session AFTER baseline.
        let session = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        // Append a third event with HLC strictly after fullCursor's watermark.
        let event3 = makeIncrementalAuditEvent(estateID: estateID, rowID: UUID(), physicalTime: 3_000)
        try await source.auditLog.append(event3)

        // Insert another row so the dirty-set is non-empty (sync requires dirty rows to proceed).
        let id2 = UUID()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: id2, adjectiveBitmap: 0b1000),
            conflictColumns: ["id"]
        )
        #expect(await session.waitForConsumedChanges(rows: 1), "the emitted observer changes must be consumed")

        // Incremental sync: only event3 should be sent (events 1 and 2 are before the watermark).
        let cursor2 = try await session.sync(from: source, to: destination, fromCursor: fullCursor).cursor
        #expect(cursor2.auditEventsWritten == 1,
                "Incremental sync should deliver only the new audit event (after watermark)")

        // Destination must have all 3 audit events total.
        let dstAuditCount2 = try await destination.auditLog.count()
        #expect(dstAuditCount2 == 3, "Destination must have all 3 audit events after incremental sync")

        // appendBatch is idempotent on (eventID, hlc): re-delivering events 1+2 would not
        // create duplicates, but we verify the incremental path only sends event3.
        // (Idempotence is tested separately in §9.2.)
    }
}
