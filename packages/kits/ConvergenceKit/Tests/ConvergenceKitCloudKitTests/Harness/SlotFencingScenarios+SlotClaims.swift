// SlotFencingScenarios+SlotClaims.swift
//
// SlotFencingScenarios (1) and (4): claims against a full registry and concurrent
// claimers on an empty one.

@testable import ConvergenceKitCloudKitTestSupport
import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

extension SlotFencingScenarios {

    // ─────────────────────────────────────────────────────────────────────────
    // Scenario 1: slotExhausted (A5 — loud failure)
    // ─────────────────────────────────────────────────────────────────────────

    /// 15 devices claim slots 1–15 via CAS on a shared FakeCloudKitDatabase.
    /// Each claimed slot has lastActiveHLC=.zero and claimedAt=now — making them
    /// recently-claimed ghosts (within the 1-hour ghost window), so none is an
    /// eviction candidate. A 16th claim finds all slots occupied and non-evictable
    /// → SyncError.slotExhausted must surface loudly to the caller (A5).
    @Test("(1) slotExhausted: 16th active claim with no eviction candidate → loud SyncError.slotExhausted")
    func slotExhaustedOnSixteenthClaim() async throws {
        let db = FakeCloudKitDatabase()
        var claimedSlots: [Int] = []

        // 15 sequential CAS claims. Deterministic order: lowest free slot first.
        for _ in 0..<15 {
            let op = p4m3ClaimOp(database: db, deviceUUID: UUID())
            let slot = try await op.claim(preferring: nil)
            claimedSlots.append(slot.slot)
        }

        // All 15 claims must land on distinct valid slots.
        #expect(Set(claimedSlots).count == 15,
                "15 sequential CAS claims must produce 15 distinct slot numbers")
        #expect(claimedSlots.allSatisfy { (1...15).contains($0) },
                "all claimed slots must be in the valid registry range 1–15")

        // 16th claim: all 15 slots active and within the ghost window (non-evictable).
        // SlotClaimOperation must throw slotExhausted.
        let op16 = p4m3ClaimOp(database: db, deviceUUID: UUID(), maxAttempts: 2)
        var caught: SyncError? = nil
        do {
            _ = try await op16.claim(preferring: nil)
            Issue.record("expected SyncError.slotExhausted but claim succeeded")
        } catch let err as SyncError {
            caught = err
        } catch {
            Issue.record("expected SyncError, got \(error)")
        }

        // A5: slotExhausted must surface loudly, not be silenced.
        guard case .slotExhausted(let activeCount) = caught else {
            Issue.record("expected .slotExhausted, got \(String(describing: caught))")
            return
        }
        #expect(activeCount > 0,
                "slotExhausted must report a positive active-slot count")
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Scenario 4: CAS race — one winner per slot, no shared nodeIDs
    // ─────────────────────────────────────────────────────────────────────────

    /// Three concurrent claimers race for an empty registry. FakeCloudKitDatabase
    /// serializes modifyRecords (actor), so exactly one wins slot 1; the losers
    /// get serverRecordChanged and retry onto different slots. After all three
    /// succeed, no two active devices share a slot number (= nodeID).
    @Test("(4) CAS race: concurrent claimers → distinct slots, no shared nodeIDs")
    func casRaceNoSharedNodeID() async throws {
        let db    = FakeCloudKitDatabase()
        let uuidA = UUID()
        let uuidB = UUID()
        let uuidC = UUID()

        let opA = p4m3ClaimOp(database: db, deviceUUID: uuidA, maxAttempts: 8)
        let opB = p4m3ClaimOp(database: db, deviceUUID: uuidB, maxAttempts: 8)
        let opC = p4m3ClaimOp(database: db, deviceUUID: uuidC, maxAttempts: 8)

        // Concurrent claims. FakeCloudKitDatabase's actor serializes modifyRecords:
        // exactly one write per slot succeeds; others collide and retry.
        async let resultA = opA.claim(preferring: nil)
        async let resultB = opB.claim(preferring: nil)
        async let resultC = opC.claim(preferring: nil)
        let (a, b, c) = try await (resultA, resultB, resultC)

        // All three must succeed with valid slot numbers.
        #expect((1...15).contains(a.slot))
        #expect((1...15).contains(b.slot))
        #expect((1...15).contains(c.slot))

        // Core property: no two active devices share a slot number (= nodeID).
        let slotSet = Set([a.slot, b.slot, c.slot])
        #expect(slotSet.count == 3,
                "concurrent claimers must hold distinct slot numbers (no shared nodeIDs); A=\(a.slot) B=\(b.slot) C=\(c.slot)")

        // Correct UUID assignment.
        #expect(a.deviceUUID == uuidA)
        #expect(b.deviceUUID == uuidB)
        #expect(c.deviceUUID == uuidC)
    }
}
