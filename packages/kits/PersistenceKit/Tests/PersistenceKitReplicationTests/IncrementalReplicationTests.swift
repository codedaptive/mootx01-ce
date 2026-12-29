// IncrementalReplicationTests.swift
//
// §10 incremental replication conformance suite.
//
// Tests exercise:
//   §10.1  Only dirty rows replicated: insert rows, baseline flush, update 3 → only 3 written
//   §10.2  Delete propagation: delete a row on source → deleted on destination
//   §10.3  Restart-resume from watermark: new session uses saved cursor, only new audit events sent
//   §10.4  Corrupt-value abort: corrupt a dirty row's non-PK column via raw SQL → sync throws,
//          no partial commit
//   §10.5  Full-snapshot path unchanged (smoke: full flush still works alongside session)
//   §10.6  Empty dirty-set returns fromCursor unchanged
//   §10.7  Session observes multiple tables
//   §10.8  Audit event delta: only new audit events after watermark replicated
//   §10.9  Abort-then-retry: aborted session restores dirty keys so the next run re-syncs them
//   §10.10 Keys dirtied during a failed run survive alongside restored keys from the abort
//   §10.B  Blob propagation via incremental replication (including SQLite observer and abort-retry)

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

// MARK: - §10 Incremental Replication Tests

@Suite("IncrementalReplicationTests", .persistenceScratchDirectory)
struct IncrementalReplicationTests {

    // MARK: - §10.1 Only dirty rows replicated

    /// §10.1 — Only dirty rows replicated.
    ///
    /// Strategy:
    ///   1. Full-flush 100 rows to destination (baseline).
    ///   2. Start session after baseline (observer fires only on future writes).
    ///   3. Update exactly 3 rows — those 3 are dirtied by the observer.
    ///   4. Incremental sync → exactly 3 rows written to destination.
    ///
    /// This confirms that incremental sync writes only the dirty-set, not all 100 rows.
    @Test func onlyDirtyRowsReplicated() async throws {
        let source = try await makeIncrementalInMemory()
        let destination = try await makeIncrementalInMemory()

        // Insert 100 rows. No session yet — these don't go into the dirty-set.
        var allIDs: [UUID] = []
        for _ in 0..<100 {
            let id = UUID()
            allIDs.append(id)
            _ = try await source.rowStore.upsert(
                table: "items",
                values: itemRow(id: id),
                conflictColumns: ["id"]
            )
        }

        // Full-flush all 100 to destination as the baseline. Session starts AFTER
        // this flush so the 100 inserts are not in the dirty-set.
        let fullCursor = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: IncSyntheticSchema.declaration
        )
        #expect(fullCursor.rowsWritten == 100, "Baseline full flush should copy all 100 rows")

        // Start the incremental session. Only writes AFTER this point are tracked.
        let session = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        // Update exactly 3 rows — these 3 become dirty.
        let dirtyIDs = Array(allIDs.prefix(3))
        for id in dirtyIDs {
            _ = try await source.rowStore.upsert(
                table: "items",
                values: itemRow(id: id, adjectiveBitmap: 0b1111, payload: Data([0xFF])),
                conflictColumns: ["id"]
            )
        }

        // Wait for consumption of all three update events.
        #expect(await session.waitForConsumedChanges(rows: 3), "the emitted observer changes must be consumed")

        // Incremental sync — should write exactly 3 rows.
        let incCursor = try await session.sync(
            from: source,
            to: destination,
            fromCursor: fullCursor
        ).cursor
        #expect(incCursor.rowsWritten == 3, "Incremental sync must write only the 3 dirty rows")

        // Destination total must still be 100 rows (updates, not inserts).
        let dstCount = try await destination.rowStore.count(table: "items", where: nil)
        #expect(dstCount == 100, "Destination should still have 100 rows")

        // The 3 dirtied rows must have updated values.
        for id in dirtyIDs {
            let rows = try await destination.rowStore.query(
                table: "items",
                where: .eq(Column(table: "items", name: "id"), .uuid(id)),
                orderBy: [], limit: nil, offset: nil
            )
            #expect(rows.count == 1)
            #expect(rows[0]["adjective_bitmap"] == .bitmap(0b1111),
                    "Dirty row \(id) should have updated adjective_bitmap")
        }
    }

    // MARK: - §10.2 Delete propagation

    /// §10.2 — Delete a row on source → destination deletes it on next incremental sync.
    ///
    /// When the session observes a delete event, the DirtySet accumulates the PK.
    /// The re-scan finds no matching row (it was deleted), so a delete is issued on
    /// the destination.
    @Test func deletePropagation() async throws {
        let source = try await makeIncrementalInMemory()
        let destination = try await makeIncrementalInMemory()

        // Insert and full-flush one row to get it into destination.
        let rowID = UUID()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: rowID),
            conflictColumns: ["id"]
        )
        let fullCursor = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: IncSyntheticSchema.declaration
        )
        #expect(fullCursor.rowsWritten == 1)

        // Start session AFTER baseline.
        let session = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        // Verify destination has the row.
        let countBefore = try await destination.rowStore.count(table: "items", where: nil)
        #expect(countBefore == 1)

        // Delete from source. Observer fires delete event, dirtying the PK.
        _ = try await source.rowStore.delete(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )

        // Wait for consumption of the delete event.
        #expect(await session.waitForConsumedChanges(rows: 1), "the emitted observer changes must be consumed")

        // Sync — re-scan finds no row → delete issued to destination.
        let delCursor = try await session.sync(
            from: source,
            to: destination,
            fromCursor: fullCursor
        ).cursor
        // rowsWritten includes the delete operation.
        #expect(delCursor.rowsWritten == 1, "Delete sync should record 1 operation")

        // Destination row must be gone.
        let countAfter = try await destination.rowStore.count(table: "items", where: nil)
        #expect(countAfter == 0, "Destination must not have the deleted row")
    }

    // MARK: - §10.3 Restart-resume from watermark

    /// §10.3 — Process restart: new session with saved cursor, only new audit events sent.
    ///
    /// Session 1 syncs rows + audit events and produces watermark W1.
    /// After session 1 is discarded (simulating restart), session 2 starts.
    /// A new row + audit event are added AFTER W1.
    /// Session 2 sync delivers only the new row and new audit event.
    @Test func restartResumeFromWatermark() async throws {
        let source = try await makeIncrementalInMemory()
        let destination = try await makeIncrementalInMemory()
        let estateID = source.configuration.estateID

        // Session 1: insert row, audit event, full-flush baseline to destination.
        let id1 = UUID()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: id1),
            conflictColumns: ["id"]
        )
        let auditEvent1 = makeIncrementalAuditEvent(estateID: estateID, rowID: id1, physicalTime: 1_000)
        try await source.auditLog.append(auditEvent1)

        let fullCursor = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: IncSyntheticSchema.declaration
        )
        // The watermark from the full flush includes auditEvent1's HLC.
        let capturedWatermark = fullCursor.hlcWatermark
        #expect(capturedWatermark != nil, "Watermark should be non-nil after flush with audit events")

        // Session 2: new session using full-flush cursor as starting watermark.
        // This simulates a restart — the previous session's dirty-set is gone but
        // the cursor (watermark) was persisted by the caller.
        let session2 = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        // Insert a new row and a new audit event with HLC strictly AFTER the watermark.
        let id2 = UUID()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: id2, adjectiveBitmap: 0b1010),
            conflictColumns: ["id"]
        )
        let auditEvent2 = makeIncrementalAuditEvent(estateID: estateID, rowID: id2, physicalTime: 2_000)
        try await source.auditLog.append(auditEvent2)

        #expect(await session2.waitForConsumedChanges(rows: 1), "the emitted observer changes must be consumed")

        let cursor2 = try await session2.sync(from: source, to: destination, fromCursor: fullCursor).cursor

        // Only the new row and new audit event should be synced.
        #expect(cursor2.rowsWritten == 1, "Second session should sync only the new row")
        // Only auditEvent2 (after the watermark) should be sent.
        #expect(cursor2.auditEventsWritten == 1,
                "Second session should sync only the new audit event (after watermark)")

        // Destination must have both rows.
        let dstCount = try await destination.rowStore.count(table: "items", where: nil)
        #expect(dstCount == 2, "Destination must have both rows after restart + incremental sync")

        // Destination must have both audit events (auditEvent1 was there from baseline).
        let dstAuditCount = try await destination.auditLog.count()
        #expect(dstAuditCount == 2, "Destination must have both audit events")
    }
}
