// KGFactAuditGateTests+Case3.swift
// Case 3 of KGFactAuditGateTests: an unanchored fact, on InMemory (3A)
// and SQLite (3B).

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension KGFactAuditGateTests {

    // MARK: - Case 3: UNANCHORED (InMemory)

    /// Case 3A — InMemory: a fact with an empty sourceDrawerID takes the
    /// null-anchor branch; the audit event must carry udcCode 0 and
    /// qidPointer 0. The retirement must succeed (null anchors are valid).
    @Test("KGFactAuditGate Case3A InMemory: empty sourceDrawerID — null anchor, both halves 0")
    func testCase3A_inMemory_unanchored() async throws {
        let store = try await makeInMemoryStore()

        let factID = "cccccccc-cccc-4ccc-8ccc-cccccccccccc"
        let fact = KGFact(
            id: factID,
            subject: "unanchored-subject",
            predicate: "is_about",
            object: "unanchored-object",
            sourceDrawerID: "",   // empty → null anchor
            addedBy: "gate-test-setup",
            filedAt: filedAt
        )
        try await store.addKGFact(fact)
        try await store.withdrawKGFact(
            id: factID, changedBy: actor, reason: nil, now: now
        )

        let rowKey = RowKeyDerivation.deterministicRowKey(from: factID)
        let events = try await store.auditEventsForRow(rowKey)

        #expect(events.count == 1,
                "exactly one audit event must be written (unanchored fact)")
        let event = try #require(events.first)
        #expect(event.afterLatticeAnchor.udcCode == 0,
                "afterLatticeAnchor.udcCode must be 0 (null anchor — empty sourceDrawerID)")
        #expect(event.afterLatticeAnchor.qidPointer == 0,
                "afterLatticeAnchor.qidPointer must be 0 (null anchor — empty sourceDrawerID)")
    }

    // MARK: - Case 3: UNANCHORED (SQLite)

    /// Case 3B — SQLite: same null-anchor assertions as Case 3A, verifying
    /// that the SQLite backend stores and retrieves the null anchor correctly.
    @Test("KGFactAuditGate Case3B SQLite: empty sourceDrawerID — null anchor, both halves 0")
    func testCase3B_sqlite_unanchored() async throws {
        let (store, url) = try await makeSQLiteStore()

        let factID = "dddddddd-dddd-4ddd-8ddd-dddddddddddd"
        let fact = KGFact(
            id: factID,
            subject: "unanchored-subject-sqlite",
            predicate: "is_about",
            object: "unanchored-object-sqlite",
            sourceDrawerID: "",
            addedBy: "gate-test-setup",
            filedAt: filedAt
        )
        try await store.addKGFact(fact)
        try await store.withdrawKGFact(
            id: factID, changedBy: actor, reason: nil, now: now
        )

        let rowKey = RowKeyDerivation.deterministicRowKey(from: factID)
        let events = try await store.auditEventsForRow(rowKey)

        #expect(events.count == 1,
                "exactly one audit event must be written (unanchored fact, SQLite)")
        let event = try #require(events.first)
        #expect(event.afterLatticeAnchor.udcCode == 0,
                "afterLatticeAnchor.udcCode must be 0 (null anchor — empty sourceDrawerID, SQLite)")
        #expect(event.afterLatticeAnchor.qidPointer == 0,
                "afterLatticeAnchor.qidPointer must be 0 (null anchor — empty sourceDrawerID, SQLite)")
    }
}
