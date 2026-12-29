// SnapshotRegistryTests.swift
//
// Tests for snapshot registry + attestations.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

struct SnapshotRegistryTests {

    func makeStorage() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
    }

    /// Schema including snapshot tables.
    func snapshotSchema() -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "SnapshotTestKit",
            version: 1,
            tables: [
                SnapshotSchema.registryTable,
                SnapshotSchema.attestationsTable,
            ]
        )
    }

    // MARK: - Snapshot registry CRUD

    @Test func createSnapshotMintsIdAndRecordsHlc() async throws {
        let storage = makeStorage()
        try await storage.open(schema: snapshotSchema())

        let hlc = HLC(physicalTime: 1_000_000, logicalCount: 1, nodeID: 0)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        let record = try await SnapshotRegistryOps.createSnapshot(
            rowStore: storage.rowStore,
            hlc: hlc,
            label: "test-snap",
            createdAt: now,
            attestations: []
        )

        #expect(record.hlc == hlc)
        #expect(record.label == "test-snap")
        #expect(record.createdAt == now)
        #expect(!record.snapshotId.rawValue.isEmpty)
    }

    @Test func listSnapshotsOrderedByHlc() async throws {
        let storage = makeStorage()
        try await storage.open(schema: snapshotSchema())

        let now = Date(timeIntervalSince1970: 1_700_000_000)

        let snap1 = try await SnapshotRegistryOps.createSnapshot(
            rowStore: storage.rowStore,
            hlc: HLC(physicalTime: 1_000, logicalCount: 1, nodeID: 0),
            label: "first",
            createdAt: now,
            attestations: []
        )
        let snap2 = try await SnapshotRegistryOps.createSnapshot(
            rowStore: storage.rowStore,
            hlc: HLC(physicalTime: 3_000, logicalCount: 1, nodeID: 0),
            label: "third",
            createdAt: now,
            attestations: []
        )
        let snap3 = try await SnapshotRegistryOps.createSnapshot(
            rowStore: storage.rowStore,
            hlc: HLC(physicalTime: 2_000, logicalCount: 1, nodeID: 0),
            label: "second",
            createdAt: now,
            attestations: []
        )

        let list = try await SnapshotRegistryOps.listSnapshots(rowStore: storage.rowStore)

        #expect(list.count == 3)
        // Ordered by HLC ascending: snap1 (1000), snap3 (2000), snap2 (3000).
        #expect(list[0].snapshotId == snap1.snapshotId)
        #expect(list[1].snapshotId == snap3.snapshotId)
        #expect(list[2].snapshotId == snap2.snapshotId)
    }

    @Test func deleteSnapshotRemovesRegistryRow() async throws {
        let storage = makeStorage()
        try await storage.open(schema: snapshotSchema())

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let snap = try await SnapshotRegistryOps.createSnapshot(
            rowStore: storage.rowStore,
            hlc: HLC(physicalTime: 1_000, logicalCount: 1, nodeID: 0),
            label: nil,
            createdAt: now,
            attestations: []
        )

        let deleted = try await SnapshotRegistryOps.deleteSnapshot(
            rowStore: storage.rowStore,
            snapshotId: snap.snapshotId
        )
        #expect(deleted == true)

        let list = try await SnapshotRegistryOps.listSnapshots(rowStore: storage.rowStore)
        #expect(list.isEmpty)
    }

    @Test func deleteNonexistentSnapshotReturnsFalse() async throws {
        let storage = makeStorage()
        try await storage.open(schema: snapshotSchema())

        let deleted = try await SnapshotRegistryOps.deleteSnapshot(
            rowStore: storage.rowStore,
            snapshotId: SnapshotId("nonexistent")
        )
        #expect(deleted == false)
    }

    @Test func nilLabelRoundTrips() async throws {
        let storage = makeStorage()
        try await storage.open(schema: snapshotSchema())

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        _ = try await SnapshotRegistryOps.createSnapshot(
            rowStore: storage.rowStore,
            hlc: HLC(physicalTime: 1_000, logicalCount: 1, nodeID: 0),
            label: nil,
            createdAt: now,
            attestations: []
        )

        let list = try await SnapshotRegistryOps.listSnapshots(rowStore: storage.rowStore)
        #expect(list.count == 1)
        #expect(list[0].label == nil)
    }

    // MARK: - Full HLC order

    @Test(arguments: pairs)
    func listSnapshotsOrdersFullHLC(pair: (HLC, HLC)) async throws {
        let storage = makeStorage()
        try await storage.open(schema: snapshotSchema())
        try await insertPair(pair, into: storage.rowStore)
        let rows = try await SnapshotRegistryOps.listSnapshots(rowStore: storage.rowStore)
        #expect(rows.map(\.label) == ["A", "B"])
        #expect(rows.map(\.hlc) == [pair.0, pair.1])
    }

    @Test func listSnapshotsBreaksHLCTiesBySnapshotID() async throws {
        let storage = makeStorage()
        try await storage.open(schema: snapshotSchema())
        let hlc = HLC(physicalTime: 123, logicalCount: 1, nodeID: 2)
        for id in ["snap-z", "snap-a"] {
            _ = try await storage.rowStore.insert(table: SnapshotTables.registry, values: [
                "snapshot_id": .text(id), "hlc": .hlc(hlc), "label": .null,
                "created_at": .timestamp(Date(timeIntervalSince1970: 1_700_000_000)),
                "physical_time": .int(123), "logical_count": .int(1), "node_id": .int(2),
            ])
        }
        let rows = try await SnapshotRegistryOps.listSnapshots(rowStore: storage.rowStore)
        #expect(rows.map { $0.snapshotId.rawValue } == ["snap-a", "snap-z"])
    }

    @Test(arguments: pairs)
    func minimumRetainableHlcUsesFullOrder(pair: (HLC, HLC)) async throws {
        let storage = makeStorage()
        try await storage.open(schema: snapshotSchema())
        try await insertPair(pair, into: storage.rowStore)
        #expect(try await GCPin.minimumRetainableHlc(rowStore: storage.rowStore) == pair.0)
    }

    @Test(arguments: [
        (pairs[0], HLC(physicalTime: 1_700_000_000_000, logicalCount: 2, nodeID: 1), true),
        (pairs[0], HLC(physicalTime: 1_700_000_000_000, logicalCount: 0, nodeID: 3), false),
        (pairs[1], HLC(physicalTime: 2_199_023_255_552, logicalCount: 0, nodeID: 1), true),
        (pairs[1], HLC(physicalTime: 2_199_023_255_550, logicalCount: 0, nodeID: 1), false),
    ])
    func isPinnedUsesFullHLC(caseRow: ((HLC, HLC), HLC, Bool)) async throws {
        let storage = makeStorage()
        try await storage.open(schema: snapshotSchema())
        try await insertPair(caseRow.0, into: storage.rowStore)
        #expect(try await GCPin.isPinned(rowStore: storage.rowStore, rowHlc: caseRow.1) == caseRow.2)
    }

    @Test func preChangeRowReadsZeroAndPins() async throws {
        let storage = makeStorage()
        let oldTable = TableDeclaration(name: SnapshotTables.registry, columns: [
            .text("snapshot_id"), .hlc("hlc"), .text("label", nullable: true), .timestamp("created_at"),
        ], primaryKey: ["snapshot_id"])
        try await storage.open(schema: SchemaDeclaration(
            kitID: "LegacySnapshot", version: 1, tables: [oldTable, SnapshotSchema.attestationsTable]))
        _ = try await storage.rowStore.insert(table: SnapshotTables.registry, values: [
            "snapshot_id": .text("legacy"),
            "hlc": .hlc(HLC(physicalTime: 1_000, logicalCount: 2, nodeID: 3)),
            "label": .null, "created_at": .timestamp(Date(timeIntervalSince1970: 1_700_000_000)),
        ])
        let columns = ["physical_time", "logical_count", "node_id"].map {
            ColumnDeclaration(name: $0, type: .int, defaultValue: .int(0))
        }
        try await storage.runAdmittedLadder(SchemaDeclaration(
            kitID: "LegacySnapshot", version: 2,
            tables: [SnapshotSchema.registryTable, SnapshotSchema.attestationsTable],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: columns.map {
                .addColumn(table: SnapshotTables.registry, column: $0)
            })]))
        let rows = try await SnapshotRegistryOps.listSnapshots(rowStore: storage.rowStore)
        #expect(rows.first?.hlc == HLC(physicalTime: 0, logicalCount: 0, nodeID: 0))
        #expect(try await GCPin.minimumRetainableHlc(rowStore: storage.rowStore) == HLC(physicalTime: 0, logicalCount: 0, nodeID: 0))
        #expect(try await GCPin.isPinned(rowStore: storage.rowStore, rowHlc: HLC(physicalTime: 1, logicalCount: 0, nodeID: 0)))
    }

    // MARK: - Corrupt registry columns

    @Test(arguments: corruptRegistry)
    func minimumRetainableHlcThrowsOnCorruptRow(row: (column: String, value: TypedValue, storedText: String)) async throws {
        let storage = makeStorage()
        try await storage.open(schema: snapshotSchema())
        _ = try await SnapshotRegistryOps.createSnapshot(
            rowStore: storage.rowStore, hlc: HLC(physicalTime: 5, logicalCount: 0, nodeID: 0), label: "valid",
            createdAt: Date(timeIntervalSince1970: 1_700_000_000), attestations: [])
        try await insertCorruptRow(row.column, row.value, into: storage.rowStore)
        let expected = StorageError.corruptStoredValue(
            table: "snapshot_registry", column: row.column, storedText: row.storedText)
        await #expect(throws: expected) { try await GCPin.minimumRetainableHlc(rowStore: storage.rowStore) }
        await #expect(throws: expected) {
            try await GCPin.isPinned(rowStore: storage.rowStore, rowHlc: HLC(physicalTime: 9, logicalCount: 0, nodeID: 0))
        }
    }

    @Test(arguments: corruptRegistry)
    func listSnapshotsThrowsOnCorruptRow(row: (column: String, value: TypedValue, storedText: String)) async throws {
        let storage = makeStorage()
        try await storage.open(schema: snapshotSchema())
        _ = try await SnapshotRegistryOps.createSnapshot(
            rowStore: storage.rowStore, hlc: HLC(physicalTime: 5, logicalCount: 0, nodeID: 0), label: "valid",
            createdAt: Date(timeIntervalSince1970: 1_700_000_000), attestations: [])
        try await insertCorruptRow(row.column, row.value, into: storage.rowStore)
        await #expect(throws: StorageError.corruptStoredValue(
            table: "snapshot_registry", column: row.column, storedText: row.storedText)) {
            try await SnapshotRegistryOps.listSnapshots(rowStore: storage.rowStore)
        }
    }
}
