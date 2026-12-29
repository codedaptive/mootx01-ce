// IncrementalReplicationTests+UnresolvedCycles.swift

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
    /// §10.C6 — The audit watermark does not advance past an unresolved cycle.
    ///
    /// A table with no declared primary key can be neither named nor
    /// reconciled. The cycle must refuse it out loud: report it, copy no audit
    /// events, and leave the watermark where it was so the next cycle re-reads
    /// the same range. Advancing it is what would make the miss permanent.
    @Test func watermarkDoesNotAdvancePastAnUnresolvedCycle() async throws {
        let source = try await makeIncrementalInMemory()
        let destination = try await makeIncrementalInMemory()
        let estateID = source.configuration.estateID

        // An audit event that a resolved cycle WOULD carry the watermark to.
        try await source.auditLog.append(
            makeIncrementalAuditEvent(estateID: estateID, rowID: UUID(), physicalTime: 9_000)
        )

        let session = IncrementalReplicationSession.start(
            source: source, schema: PKLessSyntheticSchema.declaration
        )

        let incomingHLC = HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 1)
        let fromCursor = ReplicationCursor(
            hlcWatermark: incomingHLC, rowsWritten: 0, auditEventsWritten: 0
        )

        // A value-less change on the primary-key-less table: unresolvable at
        // both granularities.
        await session.dirtySet.accumulate(
            TableChange(table: "keyless", event: .update, rowKey: nil, values: nil, hlc: nil)
        )
        #expect(
            await session.dirtySet.pendingUnresolvableTables() == ["keyless"],
            "A change on a PK-less table must be recorded as unresolvable, not dropped"
        )

        let outcome = try await session.sync(from: source, to: destination, fromCursor: fromCursor)

        #expect(!outcome.isComplete, "The cycle must report itself incomplete")
        #expect(outcome.unresolvedTables == ["keyless"], "The refusal must name the table")
        #expect(
            outcome.cursor.hlcWatermark == incomingHLC,
            "The watermark must be unmoved, got \(String(describing: outcome.cursor.hlcWatermark))"
        )
        #expect(
            outcome.cursor.auditEventsWritten == 0,
            "An incomplete cycle must copy no audit events — they move with the watermark"
        )
        #expect(
            try await destination.auditLog.iterate(after: nil, rowID: nil, limit: Int.max).isEmpty,
            "No audit event may reach the destination on an incomplete cycle"
        )
    }

    /// §10.C8 — The re-scan reconciliation is safe across DIFFERENT backend
    /// types: a durable SQLite source replicating into an InMemory destination.
    ///
    /// Every other test in this block runs SQLite→SQLite or InMemory→InMemory, so
    /// both ends decode through the same reader and their primary-key encodings
    /// necessarily agree. A cross-backend pair does not have that guarantee: the
    /// source is read through `source.rowStore` and the destination through
    /// `txn.rowStore`, and a value can round-trip into a different `TypedValue`
    /// case between the two.
    ///
    /// The two decoders DO agree for this pair and these column types — this test
    /// passes with the reconcile pass on either side of the upserts, which was
    /// checked explicitly. So it is not a guard on the pass ordering.
    ///
    /// What it is: the only test that reaches the re-scan reconciliation's
    /// SUCCESS path across a cross-backend pair and asserts that a row absent
    /// from the source is deleted at the destination. Other tests do pair
    /// SQLite with InMemory (§10.4, §10.9, §10.10, §10.B4, §10.B5), but they
    /// either abort mid-sync or exercise the blob path, so none of them covers
    /// this. That was the gap.
    @Test func rescanReconciliationIsSafeAcrossDifferentBackendTypes() async throws {
        let (source, _) = try await makeIncrementalSQLite()
        let destination = try await makeIncrementalInMemory()

        let keptID = UUID()
        let doomedID = UUID()
        _ = try await source.rowStore.insert(table: "items", values: itemRow(id: keptID, adjectiveBitmap: 0b0001))
        _ = try await source.rowStore.insert(table: "items", values: itemRow(id: doomedID))
        let fullCursor = try await StorageReplicator.flush(
            from: source, into: destination, schema: IncSyntheticSchema.declaration
        )
        #expect(try await destination.rowStore.count(table: "items", where: nil) == 2)

        let session = IncrementalReplicationSession.start(
            source: source, schema: IncSyntheticSchema.declaration
        )

        // One update (row dirt: it carries its row) and one value-less delete
        // (table dirt), both on the durable source — so the table is re-scanned
        // and reconciled against a destination of a different backend type.
        _ = try await source.rowStore.update(
            table: "items",
            values: ["adjective_bitmap": .bitmap(0b1111)],
            where: .eq(Column(table: "items", name: "id"), .uuid(keptID))
        )
        _ = try await source.rowStore.delete(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(doomedID))
        )

        #expect(await session.waitForConsumedChanges(rows: 2), "the emitted observer changes must be consumed")
        let outcome = try await session.sync(from: source, to: destination, fromCursor: fullCursor)
        #expect(outcome.isComplete)

        // The destination must end up matching the source EXACTLY: the surviving
        // row present and updated, the deleted row gone, and — the property that
        // catches a reordering — the table not emptied.
        let all = try await destination.rowStore.query(
            table: "items", where: nil, orderBy: [], limit: nil, offset: nil
        )
        #expect(
            all.count == 1,
            "Destination must hold exactly the surviving row, got \(all.count)"
        )
        #expect(all.first?.values["id"] == .uuid(keptID))
        #expect(
            all.first?.values["adjective_bitmap"] == .bitmap(0b1111),
            "The surviving row must carry the updated value"
        )
    }

    /// §10.C7 — An unresolvable change withholds the watermark without vetoing
    /// the rest of the cycle: resolvable row work still propagates.
    @Test func unresolvableChangeStillLetsResolvableWorkThrough() async throws {
        let source = try await makeIncrementalInMemory()
        let destination = try await makeIncrementalInMemory()

        let session = IncrementalReplicationSession.start(
            source: source, schema: PKLessSyntheticSchema.declaration
        )

        // One resolvable insert on the keyed table…
        let rowID = UUID()
        _ = try await source.rowStore.upsert(
            table: "items", values: itemRow(id: rowID), conflictColumns: ["id"]
        )
        #expect(await session.waitForConsumedChanges(rows: 1), "the emitted observer changes must be consumed")
        // …alongside one unresolvable change on the keyless table.
        await session.dirtySet.accumulate(
            TableChange(table: "keyless", event: .delete, rowKey: nil, values: nil, hlc: nil)
        )

        let incomingHLC = HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 1)
        let outcome = try await session.sync(
            from: source, to: destination,
            fromCursor: ReplicationCursor(
                hlcWatermark: incomingHLC, rowsWritten: 0, auditEventsWritten: 0
            )
        )

        #expect(!outcome.isComplete)
        #expect(outcome.cursor.hlcWatermark == incomingHLC, "Watermark withheld")
        #expect(
            try await destination.rowStore.count(table: "items", where: nil) == 1,
            "Resolvable row work must still reach the destination"
        )
    }
}
