// KGFactReviewTests.swift
//
// Contract 2.0.0 C17: `DrawerStore.acceptKGFact` clears the provisional bit
// (operational bit 15) through `AuditGate.admit` (verb `.mutate`) and
// writes one sealed audit row; it refuses a fact that is absent or not
// provisional, and the gate refuses a withdrawn one (`.mutate` is a self-loop
// only on the Cluster-A states: active, pending, contested, accepted).
// `FactQuery.reviewState` filters by the same bit.
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite("KGFactReviewTests", .scratchDirectory)
struct KGFactReviewTests {
    private let filedAt = Date(timeIntervalSince1970: 1_700_000_000)
    private let now = Date(timeIntervalSince1970: 1_700_000_100)
    /// Every assigned operational axis set (bits 0–13), bit 14 (factVectorsIndexed)
    /// and bit 16 (isJudgedByJev), so an accept that touched anything but bit 15
    /// shows. Insert masks bit 14 off, so `stored(_:in:)` sets it afterwards the
    /// way the span-encode duty does; insert keeps bit 16.
    private let otherBits: Int64 = (2 << 0) | (1 << 4) | (4 << 7) | (6 << 10) | (1 << 13) | (1 << 14) | KGFact.judgedByJevMask

    private func makeStore() async throws -> DrawerStore {
        try await DrawerStore(storage: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            now: filedAt)
    }

    private func fact(_ id: String, operational: Int64, adjective: Int64 = 0) -> KGFact {
        KGFact(id: id, subject: "Maya", predicate: "age", object: "34", sourceDrawerID: "",
               adjectiveBitmap: adjective, operationalBitmap: operational, filedAt: filedAt)
    }

    /// Adjective bitmap for a fact in `state`: the state in bits 0-5 and, for `.accepted`
    /// (S-1 admits accepted only at canonical, derived or proposed trust), canonical trust
    /// in bits 18-23. Seeded raw because no accept verb reaches `.pending` or `.contested`.
    private func adjective(_ state: State) -> Int64 {
        var bits = Int64(state.rawValue)
        if state == .accepted { bits |= Int64(Trust.canonical.rawValue) << 18 }
        return bits
    }

    /// Adds the fact, then sets bit 14 through `setFactVectorsIndexed` when
    /// `operational` carries it: every insert masks that derived bit off.
    private func stored(_ fact: KGFact, in store: DrawerStore) async throws {
        try await store.addKGFact(fact)
        if fact.operationalBitmap & KGFact.factVectorsIndexedFlag != 0 {
            _ = try await store.setFactVectorsIndexed(factID: fact.id, indexed: true)
        }
    }

    @Test("Accept clears only bit 15 and writes one mutate audit row with reason accepted")
    func acceptClearsOnlyTheProvisionalBit() async throws {
        let store = try await makeStore()
        try await stored(fact("f-provisional", operational: otherBits | KGFact.provisionalMask), in: store)
        try await store.acceptKGFact(id: "f-provisional", changedBy: "reviewer", now: now)
        let stored = try #require(try await store.getKGFact(id: "f-provisional"))
        #expect(!stored.isProvisional)
        #expect(stored.operationalBitmap == otherBits)
        let events = try await store.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: "f-provisional"))
        let event = try #require(events.last)
        #expect(events.count == 1)
        #expect(event.verb == "mutate" && event.reason == "accepted" && event.actor == "reviewer")
        // The audit entry carries only the fact review bits: bit 14 and every
        // other non-review bit are masked out.
        #expect(event.afterBitmaps.operational == 0)
        #expect(event.beforeBitmaps?.operational == KGFact.provisionalMask)
    }

    @Test("The accept audit entry records only the fact review bits, never bit 14")
    func acceptAuditRecordsOnlyTheReviewBits() async throws {
        let store = try await makeStore()
        try await stored(fact("f-indexed", operational: otherBits | KGFact.provisionalMask), in: store)
        #expect(try #require(try await store.getKGFact(id: "f-indexed")).isFactVectorsIndexed)
        try await store.acceptKGFact(id: "f-indexed", changedBy: "reviewer", now: now)
        let event = try #require(try await store.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: "f-indexed")).last)
        let review = KGFact.reviewBitsMask
        let before = try #require(event.beforeBitmaps?.operational)
        #expect(before & ~review == 0 && event.afterBitmaps.operational & ~review == 0, "a non-review bit reached the audit entry")
        #expect(before & KGFact.factVectorsIndexedFlag == 0 && event.afterBitmaps.operational & KGFact.factVectorsIndexedFlag == 0)
        #expect(before == review && event.afterBitmaps.operational == 0)
        // The stored row keeps bit 14 and every other bit; only bit 15 is cleared.
        #expect(try await store.getKGFact(id: "f-indexed")?.operationalBitmap == otherBits)
    }

    @Test("Accept refuses a fact that is not provisional and leaves it unchanged")
    func acceptRefusesAnAcceptedFact() async throws {
        let store = try await makeStore()
        try await stored(fact("f-manual", operational: otherBits), in: store)
        await #expect(throws: LocusKitError.invalidContent("kgFact is not provisional: f-manual")) {
            try await store.acceptKGFact(id: "f-manual", changedBy: "reviewer", now: now)
        }
        #expect(try await store.getKGFact(id: "f-manual")?.operationalBitmap == otherBits)
        #expect(try await store.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: "f-manual")).isEmpty)
    }

    @Test("Accept refuses an absent fact and a withdrawn one")
    func acceptRefusesAbsentAndWithdrawn() async throws {
        let store = try await makeStore()
        await #expect(throws: LocusKitError.invalidContent("kgFact not found: f-absent")) {
            try await store.acceptKGFact(id: "f-absent", changedBy: "reviewer", now: now)
        }
        try await store.addKGFact(fact("f-declined", operational: KGFact.provisionalMask))
        try await store.withdrawKGFact(id: "f-declined", changedBy: "reviewer", reason: "declined", now: now)
        // Withdrawal keeps bit 15 set, so the provisional check passes and the gate refuses.
        let key = RowKeyDerivation.deterministicRowKey(from: "f-declined")
        let before = try #require(try await store.getKGFact(id: "f-declined"))
        #expect(before.state == .withdrawn, "fixture: fact is withdrawn")
        #expect(before.isProvisional, "fixture: withdrawal keeps the provisional bit")
        let countBefore = try await store.auditEventCountForRow(key)

        let thrown = await #expect(throws: LocusKitError.self) {
            try await store.acceptKGFact(id: "f-declined", changedBy: "reviewer", now: now)
        }
        guard case .invalidContent(let message)? = thrown else {
            Issue.record("expected .invalidContent, got \(String(describing: thrown))")
            return
        }
        #expect(message.hasPrefix("kgFact accept rejected by gate: "))

        let after = try #require(try await store.getKGFact(id: "f-declined"))
        #expect(after.operationalBitmap == before.operationalBitmap)
        #expect(after.adjectiveBitmap == before.adjectiveBitmap)
        #expect(try await store.auditEventCountForRow(key) == countBefore)
    }

    /// A pending provisional fact: the gate admits `mutate` on pending, so accept clears
    /// only bit 15, the state stays pending, and one "accepted" mutate audit row is written.
    @Test("Accept on a pending fact clears only bit 15 and leaves the state pending")
    func acceptOnPendingFactClearsOnlyBit15() async throws {
        let store = try await makeStore()
        try await stored(fact("f-pending", operational: otherBits | KGFact.provisionalMask,
                              adjective: adjective(.pending)), in: store)
        try await store.acceptKGFact(id: "f-pending", changedBy: "reviewer", now: now)
        let after = try #require(try await store.getKGFact(id: "f-pending"))
        #expect(!after.isProvisional)
        #expect(after.operationalBitmap == otherBits)
        #expect(after.adjectiveBitmap == adjective(.pending))
        #expect(after.state == .pending)
        let events = try await store.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: "f-pending"))
        #expect(events.count == 1)
        #expect(events.last?.verb == "mutate" && events.last?.reason == "accepted")
    }

    /// A contested provisional fact: the gate admits `mutate` on contested, so accept clears
    /// only bit 15, the state stays contested, and one "accepted" mutate audit row is written.
    @Test("Accept on a contested fact clears only bit 15 and leaves the state contested")
    func acceptOnContestedFactClearsOnlyBit15() async throws {
        let store = try await makeStore()
        try await stored(fact("f-contested", operational: otherBits | KGFact.provisionalMask,
                              adjective: adjective(.contested)), in: store)
        try await store.acceptKGFact(id: "f-contested", changedBy: "reviewer", now: now)
        let after = try #require(try await store.getKGFact(id: "f-contested"))
        #expect(!after.isProvisional)
        #expect(after.operationalBitmap == otherBits)
        #expect(after.adjectiveBitmap == adjective(.contested))
        #expect(after.state == .contested)
        let events = try await store.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: "f-contested"))
        #expect(events.count == 1)
        #expect(events.last?.verb == "mutate" && events.last?.reason == "accepted")
    }

    /// An accepted provisional fact (canonical trust, S-1): the gate admits `mutate` on
    /// accepted, so accept clears only bit 15, the state stays accepted, and one "accepted"
    /// mutate audit row is written.
    @Test("Accept on an accepted fact clears only bit 15 and leaves the state accepted")
    func acceptOnAcceptedFactClearsOnlyBit15() async throws {
        let store = try await makeStore()
        try await stored(fact("f-accepted", operational: otherBits | KGFact.provisionalMask,
                              adjective: adjective(.accepted)), in: store)
        try await store.acceptKGFact(id: "f-accepted", changedBy: "reviewer", now: now)
        let after = try #require(try await store.getKGFact(id: "f-accepted"))
        #expect(!after.isProvisional)
        #expect(after.operationalBitmap == otherBits)
        #expect(after.adjectiveBitmap == adjective(.accepted))
        #expect(after.state == .accepted)
        let events = try await store.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: "f-accepted"))
        #expect(events.count == 1)
        #expect(events.last?.verb == "mutate" && events.last?.reason == "accepted")
    }

    @Test("Review state reads the provisional bit")
    func reviewStateReadsTheBit() {
        #expect(KGFactReviewState.provisional.contains(fact("p", operational: KGFact.provisionalMask)))
        #expect(!KGFactReviewState.accepted.contains(fact("p", operational: KGFact.provisionalMask)))
        #expect(KGFactReviewState.accepted.contains(fact("a", operational: otherBits)))
        #expect(!KGFactReviewState.provisional.contains(fact("a", operational: otherBits)))
    }
}
