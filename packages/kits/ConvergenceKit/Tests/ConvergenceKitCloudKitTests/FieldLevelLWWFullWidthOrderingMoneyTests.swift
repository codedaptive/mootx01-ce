@testable import ConvergenceKitCloudKitTestSupport
// FieldLevelLWWFullWidthOrderingMoneyTests.swift
//
// Money test for fieldLevelLWW ordering at real HLC magnitudes.
//
// Two spokes write the same row. Spoke A's HLC is forced strictly newer with
// advanceClock. A hub applies A first and B last, so pull order is the reverse of
// HLC order. The fieldLevelLWW column gate must keep A's value.
//
// Real magnitudes matter: small synthetic values never cross 2^40, the bound of
// HLC.packed, so they cannot show that column ordering stays lossless. ColumnHLCStore
// persists the full-width wire bytes, so the local side of the gate compares
// losslessly against the incoming PackedHLC.
//
// The test uses .fieldLevelLWW and a .uuid primary key. It stamps HLCs from
// HLCGenerator's wall clock plus advanceClock.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite("Gap 6 money test — fieldLevelLWW column edit, older-HLC arrives LAST (real magnitudes, HLC-order not pull-order)")
struct FieldLevelLWWFullWidthOrderingMoneyTests {

    // MARK: - Fixture

    static let manifest = SyncManifest(
        kitID: "TestKit",
        schemaVersion: 1,
        zoneIdentifier: "GAP6-CK",
        tables: [
            SyncedTable(
                name: "widgets",
                direction: .bidirectional,
                primaryKeyColumn: "id",
                conflictPolicy: .fieldLevelLWW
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
                    columns: [.uuid("id"), .text("note")],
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

    /// Read the (single, most-recent) outbox entry for `storage` and
    /// reconstruct the `DecodedRecord` `applyInbound` would receive on the
    /// wire — the SAME decode path `PushCycle.push()` uses. This is the REAL
    /// wire unit `recordOutbound` produced, not a hand-built stand-in.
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

    /// THE MONEY TEST.
    ///
    /// Two independent spokes write the same logical row, using the same literal `.uuid`
    /// id. Spoke A's HLC is forced strictly newer via `advanceClock`. A fresh hub applies
    /// the records in pull order: A first, B last, the reverse of HLC order. The hub must
    /// keep A's value, so the `.fieldLevelLWW` column gate must reject B's older edit.
    @Test("older-HLC column edit arriving LAST is rejected — HLC-order, not pull-order (real magnitudes)")
    func olderColumnEditArrivingLastIsRejectedByHLCOrder() async throws {
        let cloud = CloudZoneFake()
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let engineA = try await makeEngine(storage: storageA, cloud: cloud)
        let engineB = try await makeEngine(storage: storageB, cloud: cloud)
        let id = UUID()

        // Spoke B writes first in wall-clock time, but its HLC ends up older than A's,
        // because A's clock is advanced before A writes. This is clock skew, not a crash.
        let beforeB = try await OutboxStore.readBatch(from: storageB).count
        _ = try await storageB.rowStore.upsert(
            table: "widgets", values: ["id": .uuid(id), "note": .text("OLDER-must-not-win")], conflictColumns: ["id"]
        )
        _ = try await waitUntil { try await OutboxStore.readBatch(from: storageB).count > beforeB }
        let recordB = try await latestOutboundRecord(from: storageB)

        // Spoke A: advance its HLC generator well past B's, then write.
        await engineA.stateActor.advanceClock(by: 60_000)
        let beforeA = try await OutboxStore.readBatch(from: storageA).count
        _ = try await storageA.rowStore.upsert(
            table: "widgets", values: ["id": .uuid(id), "note": .text("NEWER-must-win")], conflictColumns: ["id"]
        )
        _ = try await waitUntil { try await OutboxStore.readBatch(from: storageA).count > beforeA }
        let recordA = try await latestOutboundRecord(from: storageA)

        #expect(recordA.syncMeta.hlc > recordB.syncMeta.hlc, "test precondition: A's HLC must be strictly newer than B's")

        // Both records must carry column HLCs above 2^40, the HLC.packed bound. Otherwise
        // this test would not exercise the ordering at real magnitude.
        let truncationCeiling: Int64 = 0xFF_FFFF_FFFF // 2^40 - 1, ~1.0995e12
        let noteAHLC = try #require(recordA.columnHLCs?.entries["note"])
        let noteBHLC = try #require(recordB.columnHLCs?.entries["note"])
        #expect(noteAHLC.physicalTime > truncationCeiling,
                "test precondition: record A's column HLC must exceed the old 40-bit truncation ceiling to exercise the defect")
        #expect(noteBHLC.physicalTime > truncationCeiling,
                "test precondition: record B's column HLC must exceed the old 40-bit truncation ceiling to exercise the defect")

        // Apply to a THIRD "hub" storage in PULL order: A (newer) arrives
        // FIRST, B (older) arrives LAST — pull-order reversed from HLC-order.
        let hub = try await makeStorage()
        let hubEngine = try await makeEngine(storage: hub, cloud: CloudZoneFake())
        try await hubEngine.stateActor.applyInbound(recordA, syncedTable: Self.syncedTable, storage: hub)
        try await hubEngine.stateActor.applyInbound(recordB, syncedTable: Self.syncedTable, storage: hub)

        // The hub must still show A's (newer) value: B's older column edit, arriving last,
        // must be rejected by the fieldLevelLWW column gate (FieldLWWMerge.merge, reading the
        // full-width local column HLCs from ColumnHLCStore).
        let rows = try await hub.rowStore.query(
            table: "widgets", where: .eq(Column(table: "widgets", name: "id"), .uuid(id))
        )
        #expect(rows.first?["note"] == .text("NEWER-must-win"),
                "gap 6 money test: older-HLC column edit arriving last must be rejected (HLC-order, not pull-order) — got \(String(describing: rows.first?["note"]))")
        _ = (engineB)
    }
}
