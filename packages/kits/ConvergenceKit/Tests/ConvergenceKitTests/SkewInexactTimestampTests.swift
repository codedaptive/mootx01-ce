import Testing
import Foundation
@testable import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

private func makeStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory
    ))
    try await storage.open(schema: SchemaDeclaration(
        kitID: "TestApp",
        version: 1,
        tables: [
            TableDeclaration(
                name: "items",
                columns: [.uuid("id"), .text("name")],
                primaryKey: ["id"]
            )
        ]
    ))
    try await CKSideSchema.ensure(storage: storage)
    return storage
}

// MARK: - Inexact timestamp refusal (skew-queue sites)

/// A SyncRecord JSON for table `items` whose `at` timestamp is written as `atLiteral`,
/// byte for byte, so a test names the exact wire text. The record's HLC is physical
/// time 5000, which is older than the tombstone the purge test uses.
private func recordPayload(rowKey: UUID, schemaVersion: Int, atLiteral: String) -> Data {
    Data(#"{"table":"items","event":"update","rowKey":"\#(rowKey.uuidString)","values":{"entries":{"at":{"kind":"timestamp","payload":\#(atLiteral)}}},"hlc":{"physicalTime":5000,"logicalCount":0,"nodeID":1},"schemaVersion":\#(schemaVersion),"kitID":"TestKit"}"#.utf8)
}

/// Store a held row exactly as `payload` gives it, bypassing enqueue, so the bytes
/// on disk are the bytes the test names.
private func plantHeldRow(
    _ payload: Data,
    rowKey: UUID,
    schemaVersion: Int,
    in storage: any Storage
) async throws {
    _ = try await storage.rowStore.upsertSync(
        table: CKSideSchema.pendingSkewTable,
        values: [
            "id":             .uuid(UUID()),
            "table_name":     .text("items"),
            "row_key":        .text(rowKey.uuidString),
            "schema_version": .int(Int64(schemaVersion)),
            "received_at":    .text("2026-01-01T00:00:00Z"),
            "payload":        .blob(payload),
        ],
        conflictColumns: ["id"]
    )
}

@Suite("PendingSkewQueue and SkewReplay — inexact timestamp refusal")
struct SkewInexactTimestampTests {

    /// Skew-queue purge site (PendingSkewQueue.deleteMatchingOlderThan, the decode of
    /// each held payload). Two rows for one row key are held: one whose timestamp is
    /// the exact literal 4503599627370496, and one whose timestamp is 4503599627370497.5.
    /// A tombstone newer than both would purge both records if they decode.
    ///
    /// The wire rule refuses the inexact literal, so that row is skipped and kept. The
    /// exact row decodes and is purged, which proves the purge runs on this table. A
    /// float read would round 4503599627370497.5 to 4503599627370498, decode the row,
    /// and purge it too, leaving no held row.
    @Test("skewQueueRefusesInexactTimestamp: a held row with an inexact timestamp is kept by a newer tombstone")
    func skewQueueRefusesInexactTimestamp() async throws {
        let storage = try await makeStorage()
        let rowKey = UUID()
        let exact = recordPayload(rowKey: rowKey, schemaVersion: 2, atLiteral: "4503599627370496")
        let inexact = recordPayload(rowKey: rowKey, schemaVersion: 2, atLiteral: "4503599627370497.5")
        try await plantHeldRow(exact, rowKey: rowKey, schemaVersion: 2, in: storage)
        try await plantHeldRow(inexact, rowKey: rowKey, schemaVersion: 2, in: storage)

        let purged = try await PendingSkewQueue.deleteMatchingOlderThan(
            tableName: "items",
            rowKey: rowKey,
            tombstoneHLC: PackedHLC(HLC(physicalTime: 9000, logicalCount: 0, nodeID: 1)),
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )

        #expect(purged == 1,
                "only the decodable row may be purged, got \(purged)")
        let held = try await SkewReplay.countHeld(from: storage, sideTable: CKSideSchema.pendingSkewTable)
        #expect(held == 1, "the refused row must stay held, got \(held)")

        let rows = try await storage.rowStore.query(table: CKSideSchema.pendingSkewTable, where: nil)
        guard let row = rows.first, case .blob(let stored) = row["payload"] else {
            Issue.record("the refused row is missing or its payload is not a blob")
            return
        }
        #expect(stored == inexact,
                "the refused payload must keep its bytes, with no rewrite to 4503599627370498")
    }

    /// Skew-replay site (SkewReplay.drainReady, the decode of each held payload). Two
    /// rows are held at the current schema version: one with the exact literal
    /// 4503599627370496, and one with 4503599627370497.5. The wire rule refuses the
    /// inexact literal, so only the exact row is returned for replay, and the inexact
    /// row stays queued. A float read would return both rows, the inexact one with the
    /// rounded value 4503599627370498.
    @Test("skewReplayRefusesInexactTimestamp: a held row with an inexact timestamp is not returned for replay and stays queued")
    func skewReplayRefusesInexactTimestamp() async throws {
        let storage = try await makeStorage()
        let exactKey = UUID()
        let inexactKey = UUID()
        try await plantHeldRow(
            recordPayload(rowKey: exactKey, schemaVersion: 2, atLiteral: "4503599627370496"),
            rowKey: exactKey, schemaVersion: 2, in: storage
        )
        try await plantHeldRow(
            recordPayload(rowKey: inexactKey, schemaVersion: 2, atLiteral: "4503599627370497.5"),
            rowKey: inexactKey, schemaVersion: 2, in: storage
        )

        let ready = try await SkewReplay.drainReady(
            currentVersion: 2,
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )

        #expect(ready.count == 1,
                "only the decodable row may be returned for replay, got \(ready.count)")
        #expect(ready.first?.record.rowKey == exactKey,
                "the returned record must be the decodable row")

        let held = try await SkewReplay.countHeld(from: storage, sideTable: CKSideSchema.pendingSkewTable)
        #expect(held == 2, "the refused row must stay queued, got \(held) held in total")
    }
}
