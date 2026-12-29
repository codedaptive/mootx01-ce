// KGFactAuditGateTests+Case1.swift
// Case 1 of KGFactAuditGateTests: a non-UUID id and an anchored drawer,
// on InMemory (1A) and SQLite (1B).

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension KGFactAuditGateTests {

    // MARK: - Case 1: NON-UUID id, ANCHORED (InMemory)

    /// Case 1A — InMemory: a fact whose id is NOT a UUID string produces a
    /// SHA-256-derived rowId; a fact linked to an anchored drawer produces a
    /// non-null udcQid lattice anchor on the emitted audit event.
    ///
    /// Each assertion is a separate #expect so a failure names the field:
    ///  - UUID(uuidString: nonUUIDFactID) == nil  (SHA-256 branch confirmation)
    ///  - rowId == deterministicRowKey(from: nonUUIDFactID)
    ///  - verb == "retract"
    ///  - afterLatticeAnchor.udcCode == expected
    ///  - afterLatticeAnchor.qidPointer == expected (and != 0)
    ///  - reason == the string passed in
    ///  - actor == changedBy
    ///  - afterBitmaps.adjective & 0x3F == 18 (State.withdrawn)
    ///  - exactly one event for the row key
    @Test("KGFactAuditGate Case1A InMemory: non-UUID id + anchored drawer")
    func testCase1A_inMemory_nonUUIDIdAnchored() async throws {
        let store = try await makeInMemoryStore()
        let drawerID = try await insertAnchoredDrawer(into: store)

        // Confirm the id is NOT a UUID — proves the SHA-256 branch is exercised.
        #expect(UUID(uuidString: nonUUIDFactID) == nil,
                "fact-not-a-uuid-2 must not parse as a UUID string — SHA-256 branch is the one under test")

        let fact = KGFact(
            id: nonUUIDFactID,
            subject: "gate-test-subject",
            predicate: "is_about",
            object: "gate-test-object",
            sourceDrawerID: drawerID,
            addedBy: "gate-test-setup",
            filedAt: filedAt
        )
        try await store.addKGFact(fact)
        try await store.withdrawKGFact(
            id: nonUUIDFactID, changedBy: actor, reason: reason, now: now
        )

        let rowKey = RowKeyDerivation.deterministicRowKey(from: nonUUIDFactID)
        let events = try await store.auditEventsForRow(rowKey)

        #expect(events.count == 1,
                "exactly one audit event must be written for the SHA-256-derived row key")
        let event = try #require(events.first)
        #expect(event.rowId == rowKey,
                "rowId must equal deterministicRowKey(from: non-UUID id) — SHA-256 branch")
        #expect(event.verb == "retract",
                "verb must be 'retract' (RowVerb.retract rawValue)")

        // Lattice anchor: both halves must match the expected udcQid anchor.
        // qidPointer must be non-zero so the null-anchor branch cannot pass silently.
        let expectedAnchor = LatticeAnchor.udcQid(drawerUDC, qid: drawerQID)
        #expect(event.afterLatticeAnchor.udcCode == expectedAnchor.udcCode,
                "afterLatticeAnchor.udcCode must equal LatticeAnchor.udcQid(drawerUDC, qid: drawerQID).udcCode")
        #expect(event.afterLatticeAnchor.qidPointer == expectedAnchor.qidPointer,
                "afterLatticeAnchor.qidPointer must equal LatticeAnchor.udcQid anchor's qidPointer")
        #expect(event.afterLatticeAnchor.qidPointer != 0,
                "qidPointer must be non-zero for a drawer with a non-empty wikidataQID — confirms udcQid branch, not null-anchor branch")

        #expect(event.reason == reason,
                "reason must be threaded through to the audit row")
        #expect(event.actor == actor,
                "actor must equal the changedBy parameter")
        #expect(event.afterBitmaps.adjective & 0x3F == 18,
                "adjective bits 0-5 must equal State.withdrawn.rawValue (18)")
    }

    // MARK: - Case 1: NON-UUID id, ANCHORED (SQLite)

    /// Case 1B — SQLite: same assertions as Case 1A, verifying that the
    /// PersistenceKit SQLite backend durably stores the event and that the
    /// SHA-256 row key and udcQid anchor survive the SQLite round-trip.
    @Test("KGFactAuditGate Case1B SQLite: non-UUID id + anchored drawer")
    func testCase1B_sqlite_nonUUIDIdAnchored() async throws {
        let (store, url) = try await makeSQLiteStore()
        let drawerID = try await insertAnchoredDrawer(into: store)

        #expect(UUID(uuidString: nonUUIDFactID) == nil,
                "fact-not-a-uuid-2 must not parse as a UUID string — SHA-256 branch is the one under test")

        let fact = KGFact(
            id: nonUUIDFactID,
            subject: "gate-test-subject",
            predicate: "is_about",
            object: "gate-test-object",
            sourceDrawerID: drawerID,
            addedBy: "gate-test-setup",
            filedAt: filedAt
        )
        try await store.addKGFact(fact)
        try await store.withdrawKGFact(
            id: nonUUIDFactID, changedBy: actor, reason: reason, now: now
        )

        let rowKey = RowKeyDerivation.deterministicRowKey(from: nonUUIDFactID)
        let events = try await store.auditEventsForRow(rowKey)

        #expect(events.count == 1,
                "exactly one audit event must be written (SQLite backend)")
        let event = try #require(events.first)
        #expect(event.rowId == rowKey,
                "rowId must equal deterministicRowKey(from: non-UUID id) — SHA-256 branch (SQLite)")
        #expect(event.verb == "retract",
                "verb must be 'retract' (SQLite backend)")

        let expectedAnchor = LatticeAnchor.udcQid(drawerUDC, qid: drawerQID)
        #expect(event.afterLatticeAnchor.udcCode == expectedAnchor.udcCode,
                "afterLatticeAnchor.udcCode must equal udcQid anchor (SQLite)")
        #expect(event.afterLatticeAnchor.qidPointer == expectedAnchor.qidPointer,
                "afterLatticeAnchor.qidPointer must equal udcQid anchor's qidPointer (SQLite)")
        #expect(event.afterLatticeAnchor.qidPointer != 0,
                "qidPointer must be non-zero for a drawer with a non-empty wikidataQID (SQLite)")

        #expect(event.reason == reason,
                "reason must be threaded through (SQLite)")
        #expect(event.actor == actor,
                "actor must equal changedBy (SQLite)")
        #expect(event.afterBitmaps.adjective & 0x3F == 18,
                "adjective bits 0-5 must equal State.withdrawn.rawValue (SQLite)")
    }
}
