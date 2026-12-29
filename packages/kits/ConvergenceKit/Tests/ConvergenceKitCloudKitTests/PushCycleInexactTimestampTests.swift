// PushCycleInexactTimestampTests.swift
//
// Push-site refusal for an inexact timestamp: the decode of a queued entry's values
// blob in PushCycle (the SyncValueMap decode on the .insert and .update path).
//
// Two entries are queued for two rows. One carries the exact literal 4503599627370496
// and is pushed. The other carries 4503599627370497.5, which the wire rule refuses:
// the entry is skipped, no CloudKit record is written for it, and it stays in the
// outbox. A float read would round that literal to 4503599627370498 and push it.

@testable import ConvergenceKitCloudKitTestSupport
import Testing
import Foundation
import CloudKit
import ConvergenceKit
import ConvergenceKitCloudKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

// MARK: - Helpers

/// Manifest for one bidirectional table, `items`, with a timestamp column `at`.
private func makeInexactPushManifest() -> SyncManifest {
    SyncManifest(
        kitID: "TestKit",
        schemaVersion: 1,
        zoneIdentifier: "PUSH-INEXACT-TS",
        tables: [
            SyncedTable(
                name: "items",
                direction: .bidirectional,
                primaryKeyColumn: "id",
                conflictPolicy: .lastWriterWinsByHLC
            )
        ]
    )
}

/// Open InMemoryStorage with the `items` table. The CloudKit engine creates its own
/// side tables in enable(), so none are installed here.
private func makeInexactPushStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory
    ))
    try await storage.open(schema: SchemaDeclaration(
        kitID: "TestKit",
        version: 1,
        tables: [
            TableDeclaration(
                name: "items",
                columns: [.uuid("id"), .text("title"), .timestamp("at", nullable: true)],
                primaryKey: ["id"]
            )
        ]
    ))
    return storage
}

/// A queued `items` update for `rowKey`. Its values blob carries `atLiteral` as the
/// `at` timestamp, written into the JSON byte for byte, so the test names the exact
/// wire text. The HLC is physical time 5000.
private func queuedEntry(rowKey: UUID, atLiteral: String) -> OutboxEntry {
    OutboxEntry(
        id: UUID(),
        tableName: "items",
        rowKey: rowKey.uuidString,
        event: .update,
        valuesData: Data(#"{"entries":{"id":{"kind":"uuid","payload":"\#(rowKey.uuidString)"},"at":{"kind":"timestamp","payload":\#(atLiteral)}}}"#.utf8),
        hlcWireBytes: Data(HLC(physicalTime: 5000, logicalCount: 0, nodeID: 1).wireBytes),
        enqueuedAt: "2026-01-01T00:00:00Z"
    )
}

// MARK: - Tests

@Suite("CloudKit push — inexact timestamp refusal")
struct PushCycleInexactTimestampTests {

    /// Push site (PushCycle, the decode of each queued entry's values blob). Two entries
    /// are queued for two rows: one with the exact literal 4503599627370496, and one with
    /// 4503599627370497.5. The wire rule refuses the inexact literal, so that entry is
    /// skipped. No CloudKit record is written for it, and it stays in the outbox. The
    /// exact entry is pushed and confirmed, which proves the push runs on this table.
    /// A float read would round 4503599627370497.5 to 4503599627370498 and push it.
    @Test("pushCycleRefusesInexactTimestamp: a queued entry with an inexact timestamp is not pushed and stays in the outbox")
    func pushCycleRefusesInexactTimestamp() async throws {
        let storage = try await makeInexactPushStorage()
        let cloud = CloudZoneFake()
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)
        try await engine.enable(manifest: makeInexactPushManifest(), storage: storage)

        let exactKey = UUID()
        let inexactKey = UUID()
        try await OutboxStore.append(
            entry: queuedEntry(rowKey: exactKey, atLiteral: "4503599627370496"),
            to: storage
        )
        try await OutboxStore.append(
            entry: queuedEntry(rowKey: inexactKey, atLiteral: "4503599627370497.5"),
            to: storage
        )

        let receipt = try await engine.push()

        #expect(receipt.pushed == 1,
                "only the decodable entry may be pushed, got \(receipt.pushed)")

        let records = await cloud.allDataRecords()
        #expect(records.count == 1,
                "exactly one CloudKit record may be written, got \(records.count)")
        #expect(records.first?.recordID.recordName.contains(exactKey.uuidString) == true,
                "the one record written must be the decodable row")

        let queued = try await OutboxStore.readBatch(from: storage)
        #expect(queued.count == 1,
                "the refused entry must stay in the outbox, got \(queued.count) queued")
        #expect(queued.first?.rowKey == inexactKey.uuidString,
                "the entry left in the outbox must be the refused one")

        try? await engine.disable()
    }
}
