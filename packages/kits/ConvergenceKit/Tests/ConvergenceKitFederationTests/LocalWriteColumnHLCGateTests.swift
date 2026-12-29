// LocalWriteColumnHLCGateTests.swift
//
// A local write records its column HLCs. FederationStateActor.recordOutbound persists the
// same ColumnHLCMap it ships in the outbox SyncRecord, into _fed_sync_meta_cols. The
// persist and the outbox append commit in one transaction.
//
// Without that local baseline, a delayed stale remote edit could overwrite a fresh local
// edit. FieldLWWMerge.merge applies the first write when no local column HLC exists.
//
// These tests exercise the real local-write path: a live FederationSyncEngine.enable()
// wires the storage observer, which calls recordOutbound asynchronously after a plain
// (non-sync-tagged) row write.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

@Suite("Gap 3 — local writes are HLC-gated into ColumnHLCStore (Federation)")
struct LocalWriteColumnHLCGateTests {

    // MARK: - Fixture

    static let manifest = SyncManifest(
        kitID: "TestKit",
        schemaVersion: 1,
        zoneIdentifier: "GAP3-FED",
        tables: [
            SyncedTable(
                name: "items",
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
                    name: "items",
                    columns: [.uuid("id"), .text("note")],
                    primaryKey: ["id"]
                )
            ],
            indices: [],
            migrations: []
        ))
        return storage
    }

    /// Single, unpaired engine — pairing is only needed to actually push/pull
    /// to a peer. The local-write → recordOutbound observer path fires on
    /// enable() alone.
    func makeEngine(storage: any Storage) async throws -> FederationSyncEngine {
        let engine = FederationSyncEngine()
        try await engine.enable(manifest: Self.manifest, storage: storage)
        return engine
    }

    /// Returns on the condition; the deadline only bounds failure.
    func pollUntil(
        timeout: Duration = .seconds(30),
        _ condition: @Sendable () async throws -> Bool
    ) async throws -> Bool {
        let deadline = ContinuousClock.now.advanced(by: timeout)
        while ContinuousClock.now < deadline {
            if try await condition() { return true }
            try await Task.sleep(for: .milliseconds(10))
        }
        return false
    }

    // MARK: - (a) local write records the column HLC

    @Test("a local write records the column HLC in _fed_sync_meta_cols")
    func localWriteRecordsColumnHLC() async throws {
        let storage = try await makeStorage()
        let engine = try await makeEngine(storage: storage)
        let rowID = UUID()

        let before = try await FedOutboxStore.readBatch(from: storage, table: FederationStateActor.fedOutboxTable).count
        // Plain (non-sync-tagged) upsert — this is what a host app's local
        // edit looks like. origin != .syncApply, so the storage observer
        // fires recordOutbound.
        _ = try await storage.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(rowID), "note": .text("local-edit")],
            conflictColumns: ["id"]
        )

        let observed = try await pollUntil {
            try await FedOutboxStore.readBatch(from: storage, table: FederationStateActor.fedOutboxTable).count > before
        }
        #expect(observed, "outbox must reflect the local write (recordOutbound must have run)")

        let columnHLCs = try await ColumnHLCStore.readAll(
            from: storage, sideTable: FederationStateActor.fedSyncMetaColsTable,
            tableName: "items", primaryKey: rowID)
        #expect(!columnHLCs.isEmpty,
                "local write must record a column-HLC baseline in _fed_sync_meta_cols (gap 3 fix)")
        #expect(columnHLCs.entries["note"] != nil, "note column's HLC must be recorded")
        // Keep the engine alive through the poll above (its observer task must
        // stay registered); referenced here so it isn't flagged as unused.
        _ = engine
    }

    // MARK: - (b) money test: local write survives a stale remote edit that arrives afterward

    @Test("money test: local write at HLC_local survives a stale remote edit at HLC_remote < HLC_local")
    func localWriteSurvivesStaleRemoteEdit() async throws {
        let storage = try await makeStorage()
        let engine = try await makeEngine(storage: storage)
        let actor = FederationStateActor()
        let rowID = UUID()

        // 1. Local write at HLC_local, via the REAL engine (its own actor's
        // observer, hlcGenerator, and recordOutbound).
        let before = try await FedOutboxStore.readBatch(from: storage, table: FederationStateActor.fedOutboxTable).count
        _ = try await storage.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(rowID), "note": .text("local-fresh")],
            conflictColumns: ["id"]
        )
        let observed = try await pollUntil {
            try await FedOutboxStore.readBatch(from: storage, table: FederationStateActor.fedOutboxTable).count > before
        }
        #expect(observed, "outbox must reflect the local write before the stale remote edit arrives")

        let localColumnHLCs = try await ColumnHLCStore.readAll(
            from: storage, sideTable: FederationStateActor.fedSyncMetaColsTable,
            tableName: "items", primaryKey: rowID)
        let localPackedHLC = try #require(
            localColumnHLCs.entries["note"],
            "local write must have stamped a column HLC for 'note' (gap 3 fix) — without it this test cannot construct a definitely-older remote HLC"
        )
        let localHLC = localPackedHLC.asHLC

        // 2. THEN a stale remote edit at HLC_remote < HLC_local arrives.
        // Applied through a separate FederationStateActor, driving applyInbound against the same storage.
        let staleHLC = HLC(
            physicalTime: max(0, localHLC.physicalTime - 1_000),
            logicalCount: 0, nodeID: 999
        )
        #expect(staleHLC < localHLC,
                "test precondition: constructed remote HLC must be strictly older than the local HLC")

        let staleRecord = SyncRecord(
            table: "items",
            event: .update,
            rowKey: rowID,
            values: SyncValueMap(["id": .uuid(rowID), "note": .text("STALE-REMOTE-MUST-NOT-WIN")]),
            hlc: PackedHLC(staleHLC),
            schemaVersion: 1,
            kitID: "TestKit",
            columnHLCs: ColumnHLCMap.stampAll(keys: ["note"], hlc: PackedHLC(staleHLC))
        )
        try await actor.applyInbound(staleRecord, syncedTable: Self.syncedTable, storage: storage)

        // 3. THE MONEY ASSERTION: the local value must survive. The local column HLC for
        // "note" is newer than the stale remote HLC, so the remote edit must not apply.
        let rows = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(rows.first?["note"] == .text("local-fresh"),
                "local write must survive a stale remote edit that arrives afterward (gap 3 money test) — got \(String(describing: rows.first?["note"])), the stale remote value must NOT have applied")
        _ = engine
    }
}
