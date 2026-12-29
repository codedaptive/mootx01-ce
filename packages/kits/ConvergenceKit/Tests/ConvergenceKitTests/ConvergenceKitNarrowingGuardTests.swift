// ConvergenceKitNarrowingGuardTests.swift
//
// Pins the encode-side guard on the `.timestamp` wire encoding
// (SyncValueBox.encode in SyncValueBox.swift:105). The payload is epoch seconds, and the
// range is closed at [-2^53, 2^53] (9007199254740992), where every whole second is
// an exact Double. An interval past that bound, or a non-finite one, is refused
// with an EncodingError before the Int64 conversion, which traps outside Int64's
// range. The decode and encode vectors for the full range are in
// TimestampRangeVectorTests.swift and its extension files.
//
// Each refusal here is an error thrown before any write, so none of these tests
// can reach a trap.

import Foundation
import Testing
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite("ConvergenceKit timestamp narrowing guard")
struct ConvergenceKitNarrowingGuardTests {

    @Test("A1: 2^63 seconds, above the 2^53 bound, throws EncodingError on encode")
    func twoToThe63Throws() throws {
        let box = SyncValueBox(.timestamp(Date(timeIntervalSince1970: 0x1p63)))
        #expect(throws: EncodingError.self) {
            try JSONEncoder().encode(box)
        }
    }

    @Test("A3: a held inbound record with a timestamp above 2^53 is refused by PendingSkewQueue, and nothing is held")
    func heldRecordAboveTheBoundThrows() async throws {
        let storage = try await makeStorage()
        let record = SyncRecord(
            table: "items",
            event: .update,
            rowKey: UUID(),
            values: SyncValueMap(["name": .timestamp(Date(timeIntervalSince1970: 0x1p53 + 2))]),
            hlc: PackedHLC(HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1)),
            schemaVersion: 2,
            kitID: "TestKit"
        )
        await #expect(throws: EncodingError.self) {
            try await PendingSkewQueue.enqueue(
                record,
                to: storage,
                sideTable: CKSideSchema.pendingSkewTable,
                now: Date(timeIntervalSince1970: 1_767_225_600)
            )
        }
        // The encode runs before any write, so nothing is held.
        let held = try await storage.rowStore.count(
            table: CKSideSchema.pendingSkewTable,
            where: nil
        )
        #expect(held == 0)
    }

    @Test("A4: a non-finite timestamp throws EncodingError (regression pin)",
          arguments: [Double.infinity, -Double.infinity, Double.nan])
    func nonFiniteIntervalThrows(interval: Double) throws {
        let box = SyncValueBox(.timestamp(Date(timeIntervalSince1970: interval)))
        #expect(throws: EncodingError.self) {
            try JSONEncoder().encode(box)
        }
    }
}

// MARK: - Helpers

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
