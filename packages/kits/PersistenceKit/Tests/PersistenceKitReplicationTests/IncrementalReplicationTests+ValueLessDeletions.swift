// IncrementalReplicationTests+ValueLessDeletions.swift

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
    /// §10.C3 — TOMBSTONE-THEN-REPLICATE, the confidentiality case stated
    /// directly rather than inferred from the generic update test.
    ///
    /// A withdrawal marks the row rather than removing it: `tombstoned_at` goes
    /// from null to a timestamp through a predicate update, which carries its
    /// post-update row and lands as row dirt. If that update does not travel, the destination keeps
    /// presenting a withdrawn row as live — and because a later insert would
    /// advance the destination's audit watermark anyway, the system would record
    /// that it had replicated a withdrawal it never sent.
    ///
    /// Both shapes are asserted: the withdrawn row carries its tombstone at the
    /// destination, and an expunged (hard-deleted) row is absent entirely.
    @Test func tombstonedAndExpungedRowsAreNotLiveAtDestinationAfterOneCycle() async throws {
        let (source, _) = try await makeIncrementalSQLite()
        let (destination, _) = try await makeIncrementalSQLite()

        let withdrawnID = UUID()
        let expungedID = UUID()
        let liveID = UUID()
        for id in [withdrawnID, expungedID, liveID] {
            _ = try await source.rowStore.insert(table: "items", values: itemRow(id: id))
        }
        let fullCursor = try await StorageReplicator.flush(
            from: source, into: destination, schema: IncSyntheticSchema.declaration
        )

        // Baseline: the destination shows all three rows as live (no tombstone).
        let baseline = try await destination.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(withdrawnID)),
            orderBy: [], limit: nil, offset: nil
        )
        #expect(
            baseline.first?.values["tombstoned_at"] == .null,
            "Before the withdrawal the destination copy must be live"
        )

        let session = IncrementalReplicationSession.start(
            source: source, schema: IncSyntheticSchema.declaration
        )

        // Withdrawal: tombstone the row at the source.
        let tombstoneAt = Date(timeIntervalSince1970: 1_800_000_000)
        _ = try await source.rowStore.update(
            table: "items",
            values: ["tombstoned_at": .timestamp(tombstoneAt)],
            where: .eq(Column(table: "items", name: "id"), .uuid(withdrawnID))
        )
        // Expunge: remove the row at the source outright.
        _ = try await source.rowStore.delete(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(expungedID))
        )

        #expect(await session.waitForConsumedChanges(rows: 2), "the emitted observer changes must be consumed")

        let outcome = try await session.sync(from: source, to: destination, fromCursor: fullCursor)
        #expect(outcome.isComplete, "Both changes are resolvable by re-scan")

        // The withdrawn row must carry its tombstone at the destination, so a
        // tombstone-honouring read no longer returns it as live.
        let withdrawnAtDestination = try await destination.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(withdrawnID)),
            orderBy: [], limit: nil, offset: nil
        )
        #expect(withdrawnAtDestination.count == 1)
        #expect(
            withdrawnAtDestination.first?.values["tombstoned_at"] != .null,
            "The destination must not still present a withdrawn row as live"
        )

        // The expunged row must be absent outright.
        let expungedAtDestination = try await destination.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(expungedID)),
            orderBy: [], limit: nil, offset: nil
        )
        #expect(expungedAtDestination.isEmpty, "An expunged row must not be readable at the destination")

        // The untouched row is unaffected.
        let liveAtDestination = try await destination.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(liveID)),
            orderBy: [], limit: nil, offset: nil
        )
        #expect(liveAtDestination.count == 1, "An untouched row must survive the reconciliation")
        #expect(liveAtDestination.first?.values["tombstoned_at"] == .null)
    }

    /// §10.C4 — A cycle whose only activity was deletions does not report as a
    /// no-op.
    ///
    /// The empty-dirty-set early return is what made this silent: a deletions-
    /// only cycle returned `fromCursor` verbatim, indistinguishable from an idle
    /// cycle. The cycle must now show its work.
    @Test func deletionsOnlyCycleIsNotReportedAsANoOp() async throws {
        let (source, _) = try await makeIncrementalSQLite()
        let (destination, _) = try await makeIncrementalSQLite()

        for _ in 0..<3 {
            _ = try await source.rowStore.insert(table: "items", values: itemRow())
        }
        let fullCursor = try await StorageReplicator.flush(
            from: source, into: destination, schema: IncSyntheticSchema.declaration
        )

        let session = IncrementalReplicationSession.start(
            source: source, schema: IncSyntheticSchema.declaration
        )

        // Deletions and nothing else.
        let deleted = try await source.rowStore.delete(table: "items", where: .isTrue)
        #expect(deleted == 3)

        #expect(await session.waitForConsumedChanges(rows: 3), "the emitted observer changes must be consumed")

        let outcome = try await session.sync(from: source, to: destination, fromCursor: fullCursor)

        #expect(
            !outcome.rescannedTables.isEmpty,
            "A deletions-only cycle must report the work it did, not look idle"
        )
        #expect(
            outcome.cursor.rowsWritten == 3,
            "All three deletions must be counted, got \(outcome.cursor.rowsWritten)"
        )
        #expect(
            try await destination.rowStore.count(table: "items", where: nil) == 0,
            "Destination must be emptied"
        )
    }

    /// §10.C5 — A change shaped like the PostgreSQL backend's predicate
    /// update and delete — no values AND no rowKey — still resolves.
    ///
    /// The live-server legs of the PostgreSQL suite are gated on
    /// POSTGRES_TEST_URL / PERSISTENCEKIT_PG_URL and skip when it is unset, so
    /// they cannot establish that this shape resolves. This test feeds the exact
    /// emission shape (predicate update `values: None`,
    /// `row_key: None`) through the session on a backend that is always present,
    /// so the code path PostgreSQL takes is covered on every run.
    @Test func postgresShapedChangeWithoutValuesOrRowKeyResolves() async throws {
        let source = try await makeIncrementalInMemory()
        let destination = try await makeIncrementalInMemory()

        let rowID = UUID()
        _ = try await source.rowStore.upsert(
            table: "items", values: itemRow(id: rowID, adjectiveBitmap: 0b0001), conflictColumns: ["id"]
        )
        let fullCursor = try await StorageReplicator.flush(
            from: source, into: destination, schema: IncSyntheticSchema.declaration
        )

        let session = IncrementalReplicationSession.start(
            source: source, schema: IncSyntheticSchema.declaration
        )

        // Mutate the source, then hand the session the PostgreSQL-shaped change
        // rather than the InMemory one (InMemory populates values, which would
        // exercise the row-dirt path instead of the one under test).
        _ = try await source.rowStore.update(
            table: "items",
            values: ["adjective_bitmap": .bitmap(0b1010)],
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )
        await session.dirtySet.accumulate(
            TableChange(table: "items", event: .update, rowKey: nil, values: nil, hlc: nil)
        )

        let outcome = try await session.sync(from: source, to: destination, fromCursor: fullCursor)
        #expect(outcome.rescannedTables == ["items"])

        let destRows = try await destination.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID)),
            orderBy: [], limit: nil, offset: nil
        )
        #expect(
            destRows.first?.values["adjective_bitmap"] == .bitmap(0b1010),
            "A change with neither values nor rowKey must still carry the update across"
        )
    }
}
