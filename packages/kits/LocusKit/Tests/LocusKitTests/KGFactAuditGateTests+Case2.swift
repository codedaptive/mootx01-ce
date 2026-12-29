// KGFactAuditGateTests+Case2.swift
// Case 2 of KGFactAuditGateTests: a UUID id passes through as the rowId.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension KGFactAuditGateTests {

    // MARK: - Case 2: UUID id (UUID passthrough)

    /// Case 2 — UUID id: when the fact's id IS a well-formed UUID string,
    /// `deterministicRowKey` must return that UUID unchanged (UUID passthrough
    /// branch, no SHA-256 derivation). The rowId in the audit event must equal
    /// the original UUID, not a re-derived value.
    @Test("KGFactAuditGate Case2: UUID id — rowId equals original UUID unchanged")
    func testCase2_uuidIdPassthrough() async throws {
        let store = try await makeInMemoryStore()

        let uuidFactID = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb"
        // Confirm the id IS a UUID — UUID passthrough branch is the one under test.
        let parsedUUID = try #require(UUID(uuidString: uuidFactID),
                                      "test setup: uuidFactID must be a valid UUID string")

        let fact = KGFact(
            id: uuidFactID,
            subject: "uuid-passthrough-subject",
            predicate: "is_about",
            object: "uuid-passthrough-object",
            sourceDrawerID: "",
            addedBy: "gate-test-setup",
            filedAt: filedAt
        )
        try await store.addKGFact(fact)
        try await store.withdrawKGFact(
            id: uuidFactID, changedBy: actor, reason: nil, now: now
        )

        let rowKey = RowKeyDerivation.deterministicRowKey(from: uuidFactID)
        let events = try await store.auditEventsForRow(rowKey)

        #expect(events.count == 1,
                "exactly one audit event must be written")
        let event = try #require(events.first)
        // UUID passthrough: rowId must equal the parsed UUID, not a SHA-256 derivative.
        #expect(event.rowId == parsedUUID,
                "rowId must equal the original UUID unchanged (UUID passthrough branch)")
    }
}
