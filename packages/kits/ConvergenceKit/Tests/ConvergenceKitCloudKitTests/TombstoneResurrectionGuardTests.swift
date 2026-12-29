// TombstoneResurrectionGuardTests.swift
//
// Tombstone resurrection guard in the CloudKit ApplyInbound .fieldLevelLWW arm.
//
// A stale edit whose HLC predates a tombstone must not resurrect the row. A winning tombstone
// clears the column-grain HLCs (_ck_sync_meta_cols) that the .fieldLevelLWW normal-apply arm
// merges against, so without a row-grain check a stale edit would look like a first write and
// be applied. Ordinary clock skew or a three-device race can produce that order.
//
// The guard: the .fieldLevelLWW normal-apply arm is gated on the row-grain tombstone HLC
// (_ck_sync_meta.is_deleted == 1 and its sync_hlc, the A6 signal). The tombstone-HLC read
// returns the HLC only while the row is tombstoned. An edit with a strictly lower HLC is
// rejected and the row stays deleted. An edit at or above it is a legitimate revival and applies.
//
// THE CRITICAL BOUNDARY (tested explicitly, both directions):
//   - editHLC < tombstoneHLC  → REJECT (test staleEditAfterTombstone...)
//   - editHLC > tombstoneHLC  → MUST APPLY (test freshEditAfterTombstone...)
// Getting this wrong either way is a bug: over-rejecting drops a legitimate post-delete
// edit, and under-rejecting resurrects the row.

import Testing
import Foundation
import CloudKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import ConvergenceKit
@testable import ConvergenceKitCloudKit

@Suite("Gap 2 — fieldLevelLWW tombstone-resurrection guard (CloudKit)")
struct TombstoneResurrectionGuardTests {

    // MARK: - Helpers

    func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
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
        try await CloudKitStateActor.ensureSyncMetaTable(storage: storage)
        return storage
    }

    let flwwTable = SyncedTable(
        name: "items", primaryKeyColumn: "id", conflictPolicy: .fieldLevelLWW
    )

    func makeUpsert(id: UUID, note: String, hlcTime: Int64) -> DecodedRecord {
        let hlc = HLC(physicalTime: hlcTime, logicalCount: 0, nodeID: 1)
        return DecodedRecord(
            table: "items",
            rowKey: id,
            values: ["id": .uuid(id), "note": .text(note)],
            syncMeta: SyncMeta(hlc: hlc, schemaVersion: 1, kitID: "TestKit"),
            columnHLCs: ColumnHLCMap.stampAll(keys: ["note"], hlc: PackedHLC(hlc))
        )
    }

    func makeTombstone(id: UUID, hlcTime: Int64) -> DecodedRecord {
        let hlc = HLC(physicalTime: hlcTime, logicalCount: 0, nodeID: 1)
        var decoded = DecodedRecord(
            table: "items",
            rowKey: id,
            values: [:],
            syncMeta: SyncMeta(hlc: hlc, schemaVersion: 1, kitID: "TestKit")
        )
        decoded.isTombstone = true
        return decoded
    }

    func rowExists(id: UUID, storage: any Storage) async throws -> StorageRow? {
        try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(id))
        ).first
    }

    // MARK: - (a) STALE edit after delete — must NOT resurrect

    @Test("stale edit (editHLC < tombstoneHLC) after delete: row stays deleted, no resurrection")
    func staleEditAfterTombstoneDoesNotResurrect() async throws {
        let storage = try await makeStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)
        let rowID = UUID()

        // Seed the row at T=100, then delete it at T=200.
        try await engine.applyInbound(makeUpsert(id: rowID, note: "original", hlcTime: 100),
                                       syncedTable: flwwTable, storage: storage)
        try await engine.applyInbound(makeTombstone(id: rowID, hlcTime: 200),
                                       syncedTable: flwwTable, storage: storage)
        #expect(try await rowExists(id: rowID, storage: storage) == nil, "row must be deleted after the tombstone")

        // A stale edit at T=150 (< tombstone T=200) arrives LATE — clock skew
        // or network delay, no crash involved.
        try await engine.applyInbound(makeUpsert(id: rowID, note: "STALE-MUST-NOT-RESURRECT", hlcTime: 150),
                                       syncedTable: flwwTable, storage: storage)

        // THE MONEY ASSERTION: the row must still be deleted. ColumnHLCStore has no entry for
        // "note" after the tombstone, so without the tombstone-HLC gate FieldLWWMerge.merge's
        // first-write fallback would apply the stale edit and resurrect the row.
        #expect(try await rowExists(id: rowID, storage: storage) == nil,
                "stale edit predating the tombstone must NOT resurrect the row (gap 2 money test)")
    }

    // MARK: - (b) LEGITIMATE fresh edit after delete — MUST resurrect (guard against over-reject)

    @Test("fresh edit (editHLC > tombstoneHLC) after delete: row correctly resurrects")
    func freshEditAfterTombstoneResurrectsCorrectly() async throws {
        let storage = try await makeStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)
        let rowID = UUID()

        try await engine.applyInbound(makeUpsert(id: rowID, note: "original", hlcTime: 100),
                                       syncedTable: flwwTable, storage: storage)
        try await engine.applyInbound(makeTombstone(id: rowID, hlcTime: 200),
                                       syncedTable: flwwTable, storage: storage)
        #expect(try await rowExists(id: rowID, storage: storage) == nil, "row must be deleted after the tombstone")

        // A genuinely NEW edit at T=300 (> tombstone T=200) arrives — a legitimate
        // post-delete revival (the user recreated the row).
        try await engine.applyInbound(makeUpsert(id: rowID, note: "LEGITIMATE-REVIVAL", hlcTime: 300),
                                       syncedTable: flwwTable, storage: storage)

        // THE GUARD ASSERTION: this must apply. An over-rejecting fix (for example, one that compares
        // against the wrong HLC, or uses <= instead of <) would silently drop a legitimate edit.
        let row = try await rowExists(id: rowID, storage: storage)
        #expect(row != nil, "edit newer than the tombstone must resurrect the row")
        #expect(row?["note"] == .text("LEGITIMATE-REVIVAL"), "resurrected row must carry the new edit's value")
    }

    // MARK: - (c) Trigger-agnostic: order-independence (3-device / clock-skew race variant)

    @Test("order-independence: stale-edit-then-tombstone and tombstone-then-stale-edit converge to the same (deleted) state")
    func orderIndependenceConvergesToDeletedState() async throws {
        // Estate A processes in "expected" order: edit@50, then tombstone@100.
        let storageA = try await makeStorage()
        let engineA = CloudKitStateActor(containerIdentifier: nil)
        let rowID = UUID()
        try await engineA.applyInbound(makeUpsert(id: rowID, note: "v1", hlcTime: 50),
                                        syncedTable: flwwTable, storage: storageA)
        try await engineA.applyInbound(makeTombstone(id: rowID, hlcTime: 100),
                                        syncedTable: flwwTable, storage: storageA)

        // Estate B processes the SAME two records in the OPPOSITE order — the
        // race/skew scenario: tombstone@100 arrives first, then the stale
        // edit@50 arrives late.
        let storageB = try await makeStorage()
        let engineB = CloudKitStateActor(containerIdentifier: nil)
        try await engineB.applyInbound(makeTombstone(id: rowID, hlcTime: 100),
                                        syncedTable: flwwTable, storage: storageB)
        try await engineB.applyInbound(makeUpsert(id: rowID, note: "v1", hlcTime: 50),
                                        syncedTable: flwwTable, storage: storageB)

        // Both estates must converge to the same state (deleted), whatever the arrival order.
        let rowA = try await rowExists(id: rowID, storage: storageA)
        let rowB = try await rowExists(id: rowID, storage: storageB)
        #expect(rowA == nil, "estate A (edit-then-tombstone order) must converge to deleted")
        #expect(rowB == nil, "estate B (tombstone-then-edit order) must converge to deleted")
    }
}
