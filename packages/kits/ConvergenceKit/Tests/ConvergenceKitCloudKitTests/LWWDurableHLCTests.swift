// LWWDurableHLCTests.swift
//
// LWW tests: inbound HLCs persist in the _ck_sync_meta side table and gate stale
// writes, also across a restart. They use @testable import to reach
// CloudKitStateActor.applyInbound directly, without a live CloudKit stack.

import Testing
import Foundation
import CloudKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

// MARK: - LWW durable HLC tests

@Suite("LWW durable HLC persistence")
struct LWWDurableHLCTests {

    func makeLWWStorage() async throws -> any Storage {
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
        // applyInbound reads and writes the _ck_sync_meta side table. ensureSyncMetaTable
        // delegates to CKSideSchema.ensure, which production also uses, so the schema is not
        // redeclared here.
        try await CloudKitStateActor.ensureSyncMetaTable(storage: storage)
        return storage
    }

    let syncedTable = SyncedTable(
        name: "items",
        primaryKeyColumn: "id",
        conflictPolicy: .lastWriterWinsByHLC
    )

    func makeDecoded(id: UUID, note: String, hlcTime: Int64) -> DecodedRecord {
        let hlc = HLC(physicalTime: hlcTime, logicalCount: 0, nodeID: 1)
        return DecodedRecord(
            table: "items",
            rowKey: id,
            values: ["id": .uuid(id), "note": .text(note)],
            syncMeta: SyncMeta(hlc: hlc, schemaVersion: 1, kitID: "TestKit")
        )
    }

    @Test("stale remote write does not overwrite newer local row")
    func staleRemoteDoesNotOverwriteNewerLocalRow() async throws {
        let storage = try await makeLWWStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)
        let rowID = UUID()

        // First inbound at T=1000 wins and its HLC must persist in side metadata.
        let first = makeDecoded(id: rowID, note: "first-at-T1000", hlcTime: 1000)
        try await engine.applyInbound(first, syncedTable: syncedTable, storage: storage)

        // Second inbound at T=500 is older and must be rejected: the side-metadata HLC
        // lets the guard in applyInbound reject this stale write.
        let stale = makeDecoded(id: rowID, note: "stale-at-T500", hlcTime: 500)
        try await engine.applyInbound(stale, syncedTable: syncedTable, storage: storage)

        let rows = try await storage.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )
        #expect(rows.count == 1)
        #expect(rows[0]["note"] == .text("first-at-T1000"),
                "stale remote must not overwrite the newer local row")
    }

    @Test("newer remote write overwrites older local row")
    func newerRemoteOverwritesOlderLocalRow() async throws {
        let storage = try await makeLWWStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)
        let rowID = UUID()

        // First inbound at T=500.
        let old = makeDecoded(id: rowID, note: "old-at-T500", hlcTime: 500)
        try await engine.applyInbound(old, syncedTable: syncedTable, storage: storage)

        // Second inbound at T=1000 — newer; must win.
        let newer = makeDecoded(id: rowID, note: "newer-at-T1000", hlcTime: 1000)
        try await engine.applyInbound(newer, syncedTable: syncedTable, storage: storage)

        let rows = try await storage.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )
        #expect(rows.count == 1)
        #expect(rows[0]["note"] == .text("newer-at-T1000"),
                "newer remote write must win LWW")
    }

    @Test("LWW comparison fires correctly after restart with persisted HLC")
    func lwwWorksAfterRestartWithPersistedHLC() async throws {
        let storage = try await makeLWWStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)
        let rowID = UUID()

        // Write a row at T=2000. The sync HLC persists in the _ck_sync_meta
        // side table (not on the row), so durability is proven behaviorally:
        // a FRESH actor — the restart — must still see T=2000 through storage.
        let first = makeDecoded(id: rowID, note: "local-at-T2000", hlcTime: 2000)
        try await engine.applyInbound(first, syncedTable: syncedTable, storage: storage)

        // Simulate a restart: a new actor holds no in-memory HLC state. A
        // stale second inbound at T=1500 must still be rejected — the guard
        // can only fire if the first write's HLC was persisted.
        let restarted = CloudKitStateActor(containerIdentifier: nil)
        let stale = makeDecoded(id: rowID, note: "stale-at-T1500", hlcTime: 1500)
        try await restarted.applyInbound(stale, syncedTable: syncedTable, storage: storage)

        let finalRows = try await storage.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )
        #expect(finalRows.count == 1)
        #expect(finalRows[0]["note"] == .text("local-at-T2000"),
                "persisted HLC must guard against stale inbound after restart")
    }
}
