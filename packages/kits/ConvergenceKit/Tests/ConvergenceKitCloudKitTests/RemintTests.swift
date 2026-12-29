// RemintTests.swift
//
// Tests for OutboxStore.remintAll: re-enrollment re-mints every pending
// outbox entry under the new nodeID.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKitCloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

// MARK: - Test helpers

/// Make a storage backend with the ConvergenceKit side schema applied.
private func makeStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory
    ))
    try await storage.open(schema: SchemaDeclaration(
        kitID: "Test",
        version: 1,
        tables: [TableDeclaration(name: "items", columns: [.uuid("id")], primaryKey: ["id"])]
    ))
    try await CKSideSchema.ensure(storage: storage)
    return storage
}

// MARK: - Re-mint tests

@Suite("OutboxStore.remintAll — A2 re-enrollment safety")
struct RemintTests {

    /// After remintAll, every pending outbox entry has the new nodeID in its HLC.
    ///
    /// WHY remint is safe: outbox entries are unpushed local state — no remote
    /// replica has seen these HLCs. LWW treats re-minted HLCs as the latest local
    /// writes. The new nodeID means no namespace collision with any previously-pushed HLC.
    @Test("remint: re-enrollment changes all outbox entry nodeIDs")
    func remintChangesNodeIDs() async throws {
        let storage = try await makeStorage()
        let now = Date()

        // Seed the outbox with 5 entries using nodeID=3 (old slot)
        let oldNodeID = Int32(3)
        var gen = HLCGenerator(nodeID: oldNodeID)
        let nowMs = EpochMillis.from(now)

        for i in 0..<5 {
            let hlc = try gen.send(now: nowMs + Int64(i))
            let entry = OutboxEntry(
                id: UUID(),
                tableName: "items",
                rowKey: UUID().uuidString,
                event: .insert,
                valuesData: nil,
                hlcWireBytes: Data(hlc.wireBytes),
                enqueuedAt: ISO8601DateFormatter().string(from: now)
            )
            try await OutboxStore.append(entry: entry, to: storage)
        }

        // Verify all 5 entries have nodeID=3 before remint
        let beforeEntries = try await OutboxStore.readBatch(from: storage)
        #expect(beforeEntries.count == 5)
        for entry in beforeEntries {
            #expect(nodeID(ofWireBytes: entry.hlcWireBytes) == 3,
                    "pre-remint: expected nodeID 3, got \(nodeID(ofWireBytes: entry.hlcWireBytes))")
        }

        // Re-mint all entries under new nodeID=7 (new slot after re-enrollment)
        let newNodeID = Int32(7)
        try await OutboxStore.remintAll(from: storage, newNodeID: newNodeID, nowMillis: nowMs + 10_000)

        // Verify all entries now have nodeID=7
        let afterEntries = try await OutboxStore.readBatch(from: storage)
        #expect(afterEntries.count == 5, "remint must preserve entry count")
        for entry in afterEntries {
            #expect(nodeID(ofWireBytes: entry.hlcWireBytes) == 7,
                    "post-remint: expected nodeID 7, got \(nodeID(ofWireBytes: entry.hlcWireBytes))")
        }

        // Verify the entries are still in ascending HLC order (ordering preserved)
        let hlcs = afterEntries.map { (try? HLC(wireBytes: [UInt8]($0.hlcWireBytes))) ?? .zero }
        for i in 0..<(hlcs.count - 1) {
            #expect(hlcs[i] < hlcs[i + 1], "HLC ordering must be preserved after remint")
        }
    }

    /// remintAll on an empty outbox is a no-op.
    @Test("remint: empty outbox → no-op")
    func remintEmptyOutbox() async throws {
        let storage = try await makeStorage()

        // Verify outbox is empty
        let before = try await OutboxStore.readBatch(from: storage)
        #expect(before.isEmpty)

        // remintAll on empty outbox must not throw
        try await OutboxStore.remintAll(from: storage, newNodeID: 5, nowMillis: 1_000_000)

        let after = try await OutboxStore.readBatch(from: storage)
        #expect(after.isEmpty)
    }
}
