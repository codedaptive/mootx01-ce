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

// MARK: - PendingSkewQueue clock and entry-id tests

/// 2026-01-01T00:01:00Z: a later `now`, for the re-delivery test.
private let skewNowLater = Date(timeIntervalSince1970: 1_767_225_660)

/// A SyncRecord whose entry id is fixed by its table, rowKey and HLC.
private func makeEntryRecord(
    table: String = "items",
    rowKey: UUID,
    physicalTime: Int64 = 1000,
    logicalCount: Int32 = 0,
    nodeID: Int32 = 1
) -> SyncRecord {
    SyncRecord(
        table: table,
        event: .update,
        rowKey: rowKey,
        values: SyncValueMap(["name": .text("entry")]),
        hlc: PackedHLC(HLC(physicalTime: physicalTime, logicalCount: logicalCount, nodeID: nodeID)),
        schemaVersion: 2,
        kitID: "TestKit"
    )
}

/// Enqueue `records` in the given order, all at `now`, into a fresh store, then
/// evict down to `cap`. Returns the entry ids still held and the number evicted.
private func enqueueThenEvict(
    _ records: [SyncRecord],
    now: Date,
    cap: Int
) async throws -> (held: Set<UUID>, evicted: Int) {
    let storage = try await makeStorage()
    for record in records {
        try await PendingSkewQueue.enqueue(
            record, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: now
        )
    }
    let evicted = try await PendingSkewQueue.evictIfNeeded(
        cap: cap, from: storage, sideTable: CKSideSchema.pendingSkewTable
    )
    let rows = try await storage.rowStore.query(table: CKSideSchema.pendingSkewTable, where: nil)
    let held = Set(rows.compactMap { row -> UUID? in
        guard case .uuid(let id) = row["id"] else { return nil }
        return id
    })
    return (held, evicted)
}

@Suite("PendingSkewQueue — injected now, entry id, eviction order")
struct PendingSkewQueueClockTests {

    /// Row key shared by the enqueue, golden-vector and re-delivery tests.
    private let goldenRowKey = UUID(uuidString: "11111111-2222-3333-4444-555555555555")!

    @Test("T1: enqueue stores the injected now as received_at, and the record's entry id")
    func enqueueStoresInjectedNowAndEntryID() async throws {
        let storage = try await makeStorage()
        let record = makeEntryRecord(rowKey: goldenRowKey)
        try await PendingSkewQueue.enqueue(
            record, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst
        )
        let rows = try await storage.rowStore.query(table: CKSideSchema.pendingSkewTable, where: nil)
        #expect(rows.count == 1)
        guard let row = rows.first else { return }
        guard case .text(let receivedAt) = row["received_at"] else {
            Issue.record("received_at not found or wrong type")
            return
        }
        #expect(receivedAt == "2026-01-01T00:00:00Z",
                "received_at must be the injected now, got \(receivedAt)")
        guard case .uuid(let storedID) = row["id"] else {
            Issue.record("id not found or wrong type")
            return
        }
        #expect(storedID == PendingSkewQueue.entryID(for: record),
                "the stored id must be the record's entry id")
    }

    @Test("T2: entryID matches the golden vectors G1-G3 that the Rust port also asserts")
    func entryIDMatchesGoldenVectors() {
        let g1 = makeEntryRecord(table: "items", rowKey: goldenRowKey, physicalTime: 1000, logicalCount: 0, nodeID: 1)
        let g2 = makeEntryRecord(table: "items", rowKey: goldenRowKey, physicalTime: 1000, logicalCount: 0, nodeID: 2)
        let g3 = makeEntryRecord(table: "notes", rowKey: goldenRowKey, physicalTime: 1000, logicalCount: 0, nodeID: 1)
        #expect(PendingSkewQueue.entryID(for: g1).uuidString == "1DAA3EFD-0832-86AA-9E51-25585D6D486D")
        #expect(PendingSkewQueue.entryID(for: g2).uuidString == "1DB1B2B2-1432-86AA-9E51-255AA84539DE")
        #expect(PendingSkewQueue.entryID(for: g3).uuidString == "7E16BFC2-339B-8C53-A866-9CF5DE6BBD8A")
    }

    @Test("T3: re-delivery of the same record keeps one row and refreshes received_at")
    func redeliveryUpsertsOneRow() async throws {
        let storage = try await makeStorage()
        let record = makeEntryRecord(rowKey: goldenRowKey)
        try await PendingSkewQueue.enqueue(
            record, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst
        )
        try await PendingSkewQueue.enqueue(
            record, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowLater
        )
        let held = try await SkewReplay.countHeld(from: storage, sideTable: CKSideSchema.pendingSkewTable)
        #expect(held == 1, "the same record must upsert one row, got \(held)")

        let rows = try await storage.rowStore.query(table: CKSideSchema.pendingSkewTable, where: nil)
        guard let row = rows.first else {
            Issue.record("no held row after re-delivery")
            return
        }
        guard case .text(let receivedAt) = row["received_at"] else {
            Issue.record("received_at not found or wrong type")
            return
        }
        #expect(receivedAt == "2026-01-01T00:01:00Z",
                "received_at must become the later now, got \(receivedAt)")
        guard case .uuid(let storedID) = row["id"] else {
            Issue.record("id not found or wrong type")
            return
        }
        #expect(storedID == PendingSkewQueue.entryID(for: record),
                "the re-delivered row must keep the record's entry id")
    }

    @Test("T4: eviction keeps the same entries whatever the insertion order, and evicts the lowest id")
    func evictionOrderIsReproducible() async throws {
        let rowKeys = [
            "00000000-0000-0000-0000-000000000001",
            "00000000-0000-0000-0000-000000000002",
            "00000000-0000-0000-0000-000000000003",
            "00000000-0000-0000-0000-000000000004",
        ].map { UUID(uuidString: $0)! }
        let records = rowKeys.map { makeEntryRecord(rowKey: $0) }
        let ids = records.map { PendingSkewQueue.entryID(for: $0) }
        // All four share one received_at, so the id tie-break decides the eviction.
        // UUID string order (uppercase hex, dashes at fixed places) is byte order.
        let lowest = ids.min { $0.uuidString < $1.uuidString }!

        let forward = try await enqueueThenEvict(records, now: skewNowFirst, cap: 3)
        let reverse = try await enqueueThenEvict(Array(records.reversed()), now: skewNowFirst, cap: 3)

        #expect(forward.evicted == 1, "cap 3 with 4 entries must evict one, got \(forward.evicted)")
        #expect(reverse.evicted == 1, "cap 3 with 4 entries must evict one, got \(reverse.evicted)")
        #expect(forward.held == reverse.held,
                "eviction must not depend on insertion order")
        #expect(forward.held == Set(ids).subtracting([lowest]),
                "the entry with the lowest id must be the one evicted")
    }
}
