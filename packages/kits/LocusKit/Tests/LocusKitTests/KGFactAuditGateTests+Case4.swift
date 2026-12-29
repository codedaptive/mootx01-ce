// KGFactAuditGateTests+Case4.swift
// Case 4 of KGFactAuditGateTests: the anchor drawer is absent.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension KGFactAuditGateTests {

    // MARK: - Case 4: Anchor drawer absent

    /// Case 4 — the anchor drawer is absent: `sourceDrawerID` names a drawer
    /// id not present in the estate. The retirement must succeed (graceful
    /// fallback to null anchor) rather than throwing. Both anchor halves must
    /// be 0, matching the null-anchor fallback branch in `withdrawKGFact`.
    @Test("KGFactAuditGate Case4: sourceDrawerID names absent drawer — null anchor, succeeds")
    func testCase4_absentSourceDrawer() async throws {
        let store = try await makeInMemoryStore()

        let factID = "eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee"
        let absentDrawerID = UUID().uuidString   // never inserted into the estate
        let fact = KGFact(
            id: factID,
            subject: "absent-drawer-subject",
            predicate: "is_about",
            object: "absent-drawer-object",
            sourceDrawerID: absentDrawerID,
            addedBy: "gate-test-setup",
            filedAt: filedAt
        )
        try await store.addKGFact(fact)

        // Must succeed: absent drawer falls back to null anchor, does not throw.
        try await store.withdrawKGFact(
            id: factID, changedBy: actor, reason: nil, now: now
        )

        let rowKey = RowKeyDerivation.deterministicRowKey(from: factID)
        let events = try await store.auditEventsForRow(rowKey)

        #expect(events.count == 1,
                "exactly one audit event must be written (absent source drawer)")
        let event = try #require(events.first)
        // Absent drawer → null anchor fallback.
        #expect(event.afterLatticeAnchor.udcCode == 0,
                "afterLatticeAnchor.udcCode must be 0 (absent drawer fallback to null anchor)")
        #expect(event.afterLatticeAnchor.qidPointer == 0,
                "afterLatticeAnchor.qidPointer must be 0 (absent drawer fallback to null anchor)")
    }
}
