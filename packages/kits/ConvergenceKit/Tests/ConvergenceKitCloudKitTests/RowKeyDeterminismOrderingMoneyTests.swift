@testable import ConvergenceKitCloudKitTestSupport
// RowKeyDeterminismOrderingMoneyTests.swift
// rowKey determinism, end to end. Two independent federation spokes edit the same
// logical .text-PK row, and an older-HLC edit arrives last (pull order reversed from HLC order).
//
// A .text primary key must map to the same RowKey on every spoke, so the HLC gate in
// ApplyInbound compares against the right _ck_sync_meta entry. With per-spoke random
// RowKeys, the gate falls back to first-write-wins and the last arrival wins regardless
// of HLC order.
//
// The test builds two enabled engines, one per spoke. It takes each spoke's real outbound
// SyncRecord from its _ck_outbox entry, asserts the two rowKeys agree, then applies both to
// a hub in pull order. The older edit must be rejected.
//
// The fixture uses .lastWriterWinsByHLC, which isolates the rowKey claim. The column-grain
// .fieldLevelLWW gate is covered by FieldLevelLWWFullWidthOrderingMoneyTests.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite("Gap 5 money test — two spokes, .text PK, older-HLC edit arrives LAST (HLC-order not pull-order)")
struct RowKeyDeterminismOrderingMoneyTests {

    // MARK: - Fixture

    static let manifest = SyncManifest(
        kitID: "TestKit",
        schemaVersion: 1,
        zoneIdentifier: "GAP5-CK",
        tables: [
            SyncedTable(
                name: "widgets",
                direction: .bidirectional,
                primaryKeyColumn: "id",
                conflictPolicy: .lastWriterWinsByHLC
            )
        ]
    )
    static let syncedTable = manifest.tables[0]

    func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "widgets",
                    // Single-column .text PK with non-UUID values, as LocusKit's drawers and kg_facts use.
                    columns: [.text("id"), .text("note")],
                    primaryKey: ["id"]
                )
            ],
            indices: [],
            migrations: []
        ))
        return storage
    }

    func makeEngine(storage: any Storage, cloud: CloudZoneFake) async throws -> CloudKitSyncEngine {
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)
        try await engine.enable(manifest: Self.manifest, storage: storage)
        return engine
    }

    /// Reads the most recent outbox entry for `storage` and rebuilds the `DecodedRecord` that
    /// `applyInbound` receives on the wire, using the same decode path as `PushCycle.push()`.
    /// This is the real wire unit `recordOutbound` produced, not a hand-built stand-in.
    func latestOutboundRecord(from storage: any Storage) async throws -> DecodedRecord {
        let batch = try await OutboxStore.readBatch(from: storage)
        let entry = try #require(batch.last, "expected at least one outbox entry")
        let rowKey = try #require(UUID(uuidString: entry.rowKey), "outbox entry rowKey must be a valid UUID string")
        let hlc = try HLC(wireBytes: [UInt8](entry.hlcWireBytes))
        let valuesData = try #require(entry.valuesData, "expected values for an insert/update entry")
        let valueMap = try JSONDecoder().decode(SyncValueMap.self, from: valuesData)
        let columnHLCs: ColumnHLCMap? = try entry.columnHLCsData.map { try JSONDecoder().decode(ColumnHLCMap.self, from: $0) }
        return DecodedRecord(
            table: entry.tableName,
            rowKey: rowKey,
            values: valueMap.asTypedValues,
            syncMeta: SyncMeta(hlc: hlc, schemaVersion: 1, kitID: "TestKit"),
            columnHLCs: columnHLCs
        )
    }

    @Test("two spokes' independently-minted rowKeys for the SAME .text PK value AGREE")
    func twoSpokesAgreeOnRowKey() async throws {
        let cloud = CloudZoneFake()
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let engineA = try await makeEngine(storage: storageA, cloud: cloud)
        let engineB = try await makeEngine(storage: storageB, cloud: cloud)
        let idValue = "widget-alpha"

        let beforeA = try await OutboxStore.readBatch(from: storageA).count
        _ = try await storageA.rowStore.upsert(
            table: "widgets", values: ["id": .text(idValue), "note": .text("from A")], conflictColumns: ["id"]
        )
        _ = try await waitUntil { try await OutboxStore.readBatch(from: storageA).count > beforeA }

        let beforeB = try await OutboxStore.readBatch(from: storageB).count
        _ = try await storageB.rowStore.upsert(
            table: "widgets", values: ["id": .text(idValue), "note": .text("from B")], conflictColumns: ["id"]
        )
        _ = try await waitUntil { try await OutboxStore.readBatch(from: storageB).count > beforeB }

        let recordA = try await latestOutboundRecord(from: storageA)
        let recordB = try await latestOutboundRecord(from: storageB)

        #expect(recordA.rowKey == recordB.rowKey,
                "gap 5: two independent spokes must mint the SAME rowKey for the same .text PK value")
        _ = (engineA, engineB)
    }

    /// THE MONEY TEST.
    ///
    /// Uses a UUID-shaped `.text` id, the shape of LocusKit's drawer and kg_fact ids. The hub
    /// row is found by the original `.text` id. The transport `rowKey` is what both spokes
    /// must agree on, and what the HLC gate is keyed by.
    @Test("older-HLC edit arriving LAST is rejected — HLC-order, not pull-order")
    func olderEditArrivingLastIsRejectedByHLCOrder() async throws {
        let cloud = CloudZoneFake()
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let engineA = try await makeEngine(storage: storageA, cloud: cloud)
        let engineB = try await makeEngine(storage: storageB, cloud: cloud)
        let idValue = UUID().uuidString

        // Spoke B writes first in wall-clock time, but A's clock is advanced before A writes,
        // so A's HLC is newer. This is clock skew, not a crash.
        let beforeB = try await OutboxStore.readBatch(from: storageB).count
        _ = try await storageB.rowStore.upsert(
            table: "widgets", values: ["id": .text(idValue), "note": .text("OLDER-must-not-win")], conflictColumns: ["id"]
        )
        _ = try await waitUntil { try await OutboxStore.readBatch(from: storageB).count > beforeB }
        let recordB = try await latestOutboundRecord(from: storageB)

        // Spoke A: advance its HLC generator well past B's, then write.
        await engineA.stateActor.advanceClock(by: 60_000)
        let beforeA = try await OutboxStore.readBatch(from: storageA).count
        _ = try await storageA.rowStore.upsert(
            table: "widgets", values: ["id": .text(idValue), "note": .text("NEWER-must-win")], conflictColumns: ["id"]
        )
        _ = try await waitUntil { try await OutboxStore.readBatch(from: storageA).count > beforeA }
        let recordA = try await latestOutboundRecord(from: storageA)

        #expect(recordA.rowKey == recordB.rowKey, "test precondition: both spokes must agree on rowKey")
        #expect(recordA.syncMeta.hlc > recordB.syncMeta.hlc, "test precondition: A's HLC must be strictly newer than B's")

        // Apply to a THIRD "hub" storage in PULL order: A (newer) arrives
        // FIRST, B (older) arrives LAST — pull-order reversed from HLC-order.
        let hub = try await makeStorage()
        let hubEngine = try await makeEngine(storage: hub, cloud: CloudZoneFake())
        try await hubEngine.stateActor.applyInbound(recordA, syncedTable: Self.syncedTable, storage: hub)
        try await hubEngine.stateActor.applyInbound(recordB, syncedTable: Self.syncedTable, storage: hub)

        // THE MONEY ASSERTION: the hub must still show A's (newer) value. B's older edit, arriving
        // last, must be rejected by the HLC gate in ApplyInbound: a record whose HLC is below the
        // local HLC is dropped (the .lastWriterWinsByHLC arm). Both spokes share one rowKey, so the
        // gate reads the right _ck_sync_meta entry.
        // Query by the original .text id: the stored PK keeps the payload's
        // type (see the note on this test). A `.uuid` lookup would compare a
        // mismatched TypedValue case and match nothing.
        let rows = try await hub.rowStore.query(
            table: "widgets", where: .eq(Column(table: "widgets", name: "id"), .text(idValue))
        )
        #expect(rows.first?["note"] == .text("NEWER-must-win"),
                "gap 5 money test: older-HLC edit arriving last must be rejected (HLC-order, not pull-order) — got \(String(describing: rows.first?["note"]))")
        _ = engineB
    }
}
