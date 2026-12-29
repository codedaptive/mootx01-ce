// IncrementalReplicationTests+ValueLessUpdates.swift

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
    // MARK: - §10.C Value-less changes on a durable backend
    //
    // These tests exercise SQLite update and delete changes. Deletes carry nil
    // values; updates can carry the post-update row (B-20). A named update with
    // known unchanged primary key is row dirt; a key rewrite is table dirt.

    /// §10.C1 — An update through `rowStore.update` on SQLite reaches the
    /// destination.
    ///
    /// Fails if the update's change is not recorded: SQLiteStorage.updateRows
    /// carries the post-update row and changedColumns, and if `DirtySet.accumulate`
    /// recorded nothing the dirty set would come back empty and `sync` would take
    /// the early return, reporting success having replicated nothing.
    @Test func updateThroughRowStorePropagatesOnSQLite() async throws {
        let (source, _) = try await makeIncrementalSQLite()
        let (destination, _) = try await makeIncrementalSQLite()

        let rowID = UUID()
        _ = try await source.rowStore.insert(table: "items", values: itemRow(id: rowID, adjectiveBitmap: 0b0001))
        let fullCursor = try await StorageReplicator.flush(
            from: source, into: destination, schema: IncSyntheticSchema.declaration
        )
        #expect(fullCursor.rowsWritten == 1)

        let session = IncrementalReplicationSession.start(
            source: source, schema: IncSyntheticSchema.declaration
        )

        // Predicate update that leaves the primary key alone.
        let updated = try await source.rowStore.update(
            table: "items",
            values: ["adjective_bitmap": .bitmap(0b1111)],
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )
        #expect(updated == 1, "Source update must affect exactly one row")

        // The change carries its row and keeps the key, so it lands as row dirt.
        #expect(await session.waitForConsumedChanges(rows: 1), "the update must be consumed")
        #expect(
            await session.dirtySet.count() == 1,
            "An update that keeps the primary key must name its row"
        )
        #expect(
            await session.dirtySet.pendingRescanTables() == [],
            "An update that names its row needs no re-scan"
        )

        let outcome = try await session.sync(from: source, to: destination, fromCursor: fullCursor)
        #expect(outcome.rescannedTables == [], "The cycle must not re-scan for a named row")
        #expect(outcome.isComplete, "Nothing here is unresolvable")

        let destRows = try await destination.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID)),
            orderBy: [], limit: nil, offset: nil
        )
        #expect(destRows.count == 1, "Destination must still hold the row")
        #expect(
            destRows.first?.values["adjective_bitmap"] == .bitmap(0b1111),
            "Destination must carry the UPDATED value, not the pre-update one"
        )
    }

    /// K-258 / B-11: repeat the insert → flush → start → update sequence from
    /// `updateThroughRowStorePropagatesOnSQLite`, with the update rewriting the
    /// primary key so it lands as table dirt (B-20) and names no row of its own.
    /// The update must mark the table for re-scan without admitting the
    /// pre-start insert's key.
    // slow: 256 fresh-estate subscription-boundary rounds retain margin beyond the observed missed-delivery rounds.
    @Test func sessionNeverAccumulatesChangeCommittedBeforeStartOnSQLite() async throws {
        try await checkPreStartChangeOnSQLite(flushBeforeStart: true)
    }

    /// Exercise the same subscription boundary without a snapshot flush between
    /// the insert and `start`.
    // slow: 256 fresh-estate subscription-boundary rounds retain margin beyond the observed missed-delivery rounds.
    @Test func sessionNeverAccumulatesChangeCommittedBeforeStartWithoutFlushOnSQLite() async throws {
        try await checkPreStartChangeOnSQLite(flushBeforeStart: false)
    }

    /// §10.C2 — A delete through `rowStore.delete` on SQLite removes the
    /// destination row.
    ///
    /// Fails for the same reason as §10.C1. This is the confidentiality case in its
    /// simplest form: the replica must not keep content the source removed.
    @Test func deleteThroughRowStorePropagatesOnSQLite() async throws {
        let (source, _) = try await makeIncrementalSQLite()
        let (destination, _) = try await makeIncrementalSQLite()

        let doomedID = UUID()
        let survivorID = UUID()
        _ = try await source.rowStore.insert(table: "items", values: itemRow(id: doomedID))
        _ = try await source.rowStore.insert(table: "items", values: itemRow(id: survivorID))
        let fullCursor = try await StorageReplicator.flush(
            from: source, into: destination, schema: IncSyntheticSchema.declaration
        )
        #expect(try await destination.rowStore.count(table: "items", where: nil) == 2)

        let session = IncrementalReplicationSession.start(
            source: source, schema: IncSyntheticSchema.declaration
        )

        _ = try await source.rowStore.delete(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(doomedID))
        )

        #expect(await session.waitForConsumedChanges(rows: 1), "the emitted observer changes must be consumed")

        let outcome = try await session.sync(from: source, to: destination, fromCursor: fullCursor)
        #expect(outcome.isComplete)

        let remaining = try await destination.rowStore.query(
            table: "items", where: nil, orderBy: [], limit: nil, offset: nil
        )
        #expect(remaining.count == 1, "Destination must hold exactly the surviving row")
        #expect(
            remaining.first?.values["id"] == .uuid(survivorID),
            "The row that survived at the source is the one that must survive at the destination"
        )
        // The reconciliation must not overreach: a row the source still has is
        // not collateral damage.
        let doomedAtDestination = try await destination.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(doomedID)),
            orderBy: [], limit: nil, offset: nil
        )
        #expect(doomedAtDestination.isEmpty, "The deleted row must be gone from the destination")
    }
}
