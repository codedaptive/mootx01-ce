// KGFactAuditGateTests+Validation.swift
// The input-validation case of KGFactAuditGateTests: an empty changedBy.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension KGFactAuditGateTests {

    // MARK: - Validation: empty changedBy

    /// Input-validation test: passing an empty changedBy is rejected by the
    /// pre-gate input guard before the transaction opens. No audit row is written
    /// and the fact remains active (adjective bits 0-5 == 0).
    @Test("KGFactAuditGate Validation: empty changedBy throws LocusKitError")
    func testValidation_emptyChangedByThrows() async throws {
        let store = try await makeInMemoryStore()
        let factID = "ffffffff-ffff-4fff-8fff-ffffffffffff"
        let fact = KGFact(
            id: factID,
            subject: "validation-subject",
            predicate: "is_about",
            object: "validation-object",
            sourceDrawerID: "",
            addedBy: "gate-test-setup",
            filedAt: filedAt
        )
        try await store.addKGFact(fact)

        await #expect(throws: LocusKitError.self) {
            try await store.withdrawKGFact(id: factID, changedBy: "", reason: nil, now: now)
        }

        let loaded = try #require(try await store.getKGFact(id: factID))
        #expect(loaded.adjectiveBitmap & 0x3F == 0,
                "adjective bits 0-5 must remain 0 (active) after a rejected withdrawal")
    }
}
