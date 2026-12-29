// FederationTombstoneGateLiveTests.swift
//
// Proves the Federation tombstone gate fires at real HLC magnitude, above the 40-bit
// ceiling (0xFF_FFFF_FFFF). Two gates apply:
//   - Row grain: applyInbound compares the incoming HLC with the stored row HLC in
//     _fed_sync_meta, which is full-width (sync_hlc_wire).
//   - Column grain: FieldLWWMerge.tombstoneWins compares a tombstone with the stored
//     column HLCs (ColumnHLCStore) under fieldLevelLWW.
//
// Scenarios:
//   (a) a stale delete, with an older HLC than a local column edit, is rejected, so the
//       row survives (edit-beats-delete). fieldLevelLWW.
//   (b) a stale edit, with an older HLC than an applied tombstone, does not resurrect the
//       row. lastWriterWinsByHLC.
//   (c) the same as (b), under fieldLevelLWW.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

@Suite("Gap 6 headline — Federation tombstone gate LIVE at real magnitude (D38.1)")
struct FederationTombstoneGateLiveTests {

    // MARK: - Fixture

    /// Real-magnitude physicalTime values. Both exceed `truncationCeiling`,
    /// 0xFF_FFFF_FFFF (about 1.0995e12), the largest value a 40-bit field holds.
    static let truncationCeiling: Int64 = 0xFF_FFFF_FFFF
    static let olderMs: Int64 = 1_784_477_440_577
    static let newerMs: Int64 = 1_784_477_500_577

    func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [.uuid("id"), .text("note")],
                    primaryKey: ["id"]
                )
            ],
            indices: [],
            migrations: []
        ))
        try await FederationStateActor.ensureFedSyncMetaTable(storage: storage)
        return storage
    }

    static let fieldLWWTable = SyncedTable(
        name: "items",
        direction: .bidirectional,
        primaryKeyColumn: "id",
        conflictPolicy: .fieldLevelLWW
    )

    static let lwwTable = SyncedTable(
        name: "items",
        direction: .bidirectional,
        primaryKeyColumn: "id",
        conflictPolicy: .lastWriterWinsByHLC
    )

    func makeUpsert(id: UUID, note: String, hlcTime: Int64, columnHLC: Bool) -> SyncRecord {
        let hlc = HLC(physicalTime: hlcTime, logicalCount: 0, nodeID: 1)
        return SyncRecord(
            table: "items",
            event: .update,
            rowKey: id,
            values: SyncValueMap(["id": .uuid(id), "note": .text(note)]),
            hlc: PackedHLC(hlc),
            schemaVersion: 1,
            kitID: "TestKit",
            columnHLCs: columnHLC ? ColumnHLCMap(entries: ["note": PackedHLC(hlc)]) : nil
        )
    }

    func makeTombstone(id: UUID, hlcTime: Int64) -> SyncRecord {
        let hlc = HLC(physicalTime: hlcTime, logicalCount: 0, nodeID: 1)
        return SyncRecord(
            table: "items",
            event: .delete,
            rowKey: id,
            values: nil,
            hlc: PackedHLC(hlc),
            schemaVersion: 1,
            kitID: "TestKit"
        )
    }

    // MARK: - (a) edit-beats-delete at real magnitude, fieldLevelLWW
    //
    // This scenario is gated by FieldLWWMerge.tombstoneWins(tombstoneHLC:localColumnHLCs:),
    // which compares against the column HLCs read from ColumnHLCStore.
    @Test("(a) stale tombstone (older HLC) does not delete a row edited at a newer HLC — fieldLevelLWW, real magnitude")
    func staleDeleteRejectedRealMagnitudeFieldLWW() async throws {
        let storage = try await makeStorage()
        let actor = FederationStateActor()
        let rowID = UUID()

        #expect(Self.olderMs > Self.truncationCeiling, "test precondition: real magnitude")
        #expect(Self.newerMs > Self.truncationCeiling, "test precondition: real magnitude")

        // Local column edit at the NEWER real-magnitude HLC.
        try await actor.applyInbound(
            makeUpsert(id: rowID, note: "keep-me", hlcTime: Self.newerMs, columnHLC: true),
            syncedTable: Self.fieldLWWTable, storage: storage)

        let rowsAfterEdit = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(rowsAfterEdit.first?["note"] == .text("keep-me"), "test precondition: edit applied")

        // A STALE delete at the OLDER real-magnitude HLC arrives.
        try await actor.applyInbound(
            makeTombstone(id: rowID, hlcTime: Self.olderMs),
            syncedTable: Self.fieldLWWTable, storage: storage)

        // THE MONEY ASSERTION: edit-beats-delete — the row must survive.
        let rowsAfterTombstone = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(rowsAfterTombstone.count == 1,
                "gap 6 federation tombstone gate LIVE: stale delete (older HLC) must be rejected — row must survive (edit-beats-delete)")
        #expect(rowsAfterTombstone.first?["note"] == .text("keep-me"),
                "surviving row must retain its edited value")
    }

    // MARK: - (b) stale edit does not resurrect, lastWriterWinsByHLC

    @Test("(b) stale edit (older HLC) does not resurrect a row already tombstoned at a newer HLC — lastWriterWinsByHLC, real magnitude")
    func staleEditDoesNotResurrectRealMagnitudeLWW() async throws {
        let storage = try await makeStorage()
        let actor = FederationStateActor()
        let rowID = UUID()

        // Seed the row at the OLDER HLC, then delete it at the NEWER real-magnitude HLC.
        try await actor.applyInbound(
            makeUpsert(id: rowID, note: "temp", hlcTime: Self.olderMs, columnHLC: false),
            syncedTable: Self.lwwTable, storage: storage)
        try await actor.applyInbound(
            makeTombstone(id: rowID, hlcTime: Self.newerMs),
            syncedTable: Self.lwwTable, storage: storage)

        let rowsAfterDelete = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(rowsAfterDelete.isEmpty, "test precondition: row must be deleted")

        // A STALE edit at an HLC OLDER than the tombstone arrives (pull-order
        // reversed from HLC-order — the row's delete has already synced).
        try await actor.applyInbound(
            makeUpsert(id: rowID, note: "STALE-must-not-resurrect", hlcTime: Self.olderMs, columnHLC: false),
            syncedTable: Self.lwwTable, storage: storage)

        // THE MONEY ASSERTION: the stale-resurrect guard must fire — no
        // ghost row appears at real magnitude.
        let rowsAfterStaleEdit = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(rowsAfterStaleEdit.isEmpty,
                "gap 6 federation tombstone gate LIVE: stale edit (older HLC) arriving after a tombstone must NOT resurrect the row")
    }

    // MARK: - (c) same scenario as (b) but under fieldLevelLWW

    @Test("(c) stale edit (older HLC) does not resurrect a row already tombstoned at a newer HLC — fieldLevelLWW, real magnitude")
    func staleEditDoesNotResurrectRealMagnitudeFieldLWW() async throws {
        let storage = try await makeStorage()
        let actor = FederationStateActor()
        let rowID = UUID()

        try await actor.applyInbound(
            makeUpsert(id: rowID, note: "temp", hlcTime: Self.olderMs, columnHLC: true),
            syncedTable: Self.fieldLWWTable, storage: storage)
        try await actor.applyInbound(
            makeTombstone(id: rowID, hlcTime: Self.newerMs),
            syncedTable: Self.fieldLWWTable, storage: storage)

        let rowsAfterDelete = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(rowsAfterDelete.isEmpty, "test precondition: row must be deleted")

        // A stale edit older than the row-grain tombstone HLC, in the .fieldLevelLWW
        // normal-apply arm.
        try await actor.applyInbound(
            makeUpsert(id: rowID, note: "STALE-must-not-resurrect", hlcTime: Self.olderMs, columnHLC: true),
            syncedTable: Self.fieldLWWTable, storage: storage)

        let rowsAfterStaleEdit = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(rowsAfterStaleEdit.isEmpty,
                "gap 6 federation tombstone gate LIVE (gap 2 arm): stale edit (older HLC) must NOT resurrect the row under fieldLevelLWW")
    }
}
