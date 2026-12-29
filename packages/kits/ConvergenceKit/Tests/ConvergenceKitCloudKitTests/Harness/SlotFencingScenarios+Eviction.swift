// SlotFencingScenarios+Eviction.swift
//
// SlotFencingScenarios (2) and (6): which slot a claim evicts, through the
// long-inactivity path and the ghost fast-path.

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
    // Scenario 2: eviction with 2026-scale packed-round-trip HLC
    // ─────────────────────────────────────────────────────────────────────────

    /// 14 active non-evictable slots + 1 long-inactive slot whose lastActiveHLC
    /// physicalTime is 35 days ago expressed as a full-width 2026 Unix-ms value.
    /// That value (~1.749e12) exceeds 2^40 (~1.10e12), so it truncates to its
    /// 40-bit residue when packed via HLC.packed and re-read via HLC(packed:).
    ///
    /// WHY THE 2026-SCALE PATH MATTERS: evictionCandidate() masks both sides to 40 bits before
    /// comparing. Without that, a truncated physicalTime against a full-width now makes every
    /// non-ghost slot look about 35 years stale, so all of them become eligible. Here only the
    /// genuinely inactive slot qualifies, and the 16th claim evicts it.
    @Test("(2) eviction: 16th claim with 2026-scale inactive HLC slot → evict slot 15 + epoch bump (40-bit truncation regression territory)")
    func evictionWithPackedRoundTripHLC() async throws {
        let db = FakeCloudKitDatabase()
        let now = Date()

        // 14 active non-evictable slots: HLC.zero + claimedAt=now.
        // lastActiveHLC=.zero means "never heartbeated" and claimedAt=now means
        // the 1-hour ghost window has not passed → not evictable via ghost fast-path
        // and no physicalTime to compare via the long-inactivity path.
        for slotNumber in 1...14 {
            let slot = p4m3Slot(slotNumber: slotNumber, lastActiveHLC: HLC.zero, claimedAt: now)
            await db.seed(record: SlotRecordMapping.record(from: slot, zoneID: p4m3ZoneID))
        }

        // Slot 15: long-inactive. physicalTime is full-width 2026-scale (> 2^40).
        let nowMs            = EpochMillis.from(now)  // ~1.75e12
        let thirtyFiveDaysMs = Int64(35 * 24 * 60 * 60 * 1000)
        let evictablePhysMs  = nowMs - thirtyFiveDaysMs  // still > 2^40, truncates on pack

        let inactiveSlot = p4m3Slot(
            slotNumber: 15,
            epoch: 3,
            // Full-width physicalTime. When packed via HLC.packed (40-bit physical field)
            // then re-read via HLC(packed:), physicalTime becomes evictablePhysMs & 0xFF_FFFF_FFFF.
            // SlotTable.evictionCandidate() masks BOTH sides before comparing, so the
            // 35-day delta survives the truncation correctly.
            lastActiveHLC: HLC(physicalTime: evictablePhysMs, logicalCount: 0, nodeID: 15),
            claimedAt: Date(timeIntervalSince1970: now.timeIntervalSince1970 - 35 * 24 * 60 * 60)
        )
        // Seed via SlotRecordMapping to exercise the encode/decode path that
        // real CloudKit registry records use (pack → CKRecord field → unpack).
        await db.seed(record: SlotRecordMapping.record(from: inactiveSlot, zoneID: p4m3ZoneID))

        // 16th device claims with a fixed clock = now so the eviction math is
        // symmetric with our evictablePhysMs setup above.
        let newDeviceUUID = UUID()
        let op = SlotClaimOperation(
            database: db,
            zoneID: p4m3ZoneID,
            deviceUUID: newDeviceUUID,
            maxAttempts: 5,
            rng: { 0.5 },
            clock: { now },
            sleep: { _ in }
        )
        let claimed = try await op.claim(preferring: nil)

        // Slot 15 must be evicted (only slot with lastActiveHLC beyond 30 days).
        #expect(claimed.slot      == 15,          "slot 15 must be the eviction candidate")
        #expect(claimed.epoch     == 4,           "epoch must bump 3 → 4 on eviction")
        #expect(claimed.deviceUUID == newDeviceUUID)
        #expect(claimed.lastActiveHLC == HLC.zero, "lastActiveHLC must be .zero after eviction")
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Scenario 6: Ghost fast-path vs heartbeated and recent slots
    // ─────────────────────────────────────────────────────────────────────────

    /// Ghost fast-path eviction:
    ///   - old ghost (HLC.zero, claimedAt > SlotGhostWindow ago)      → evictable via fast-path
    ///   - recent ghost (HLC.zero, claimedAt < SlotGhostWindow ago)   → NOT evictable
    ///   - heartbeated-active (non-zero HLC within 30-day window)      → NOT evictable
    ///   - heartbeated-stale (non-zero HLC beyond 30-day window)       → evictable via slow-path
    ///
    /// The ghost fast-path fires FIRST so old ghost slots are freed quickly
    /// (in ~1 hour) rather than waiting 30 days for the long-inactivity path.
    @Test("(6) ghost fast-path: old ghost → evictable; recent ghost + heartbeated-active → not; stale heartbeat → evictable")
    func ghostFastPathEviction() {
        let now   = Date()
        let nowMs = EpochMillis.from(now)

        // Slot 1: old ghost — HLC.zero, claimedAt past the 1-hour ghost window → EVICTABLE.
        let ghostOld = p4m3Slot(
            slotNumber: 1,
            lastActiveHLC: HLC.zero,
            claimedAt: Date().addingTimeInterval(-(SlotGhostWindow + 120))  // 1 hr + 2 min ago
        )

        // Slot 2: recent ghost — HLC.zero, claimedAt right now → NOT evictable (within window).
        let ghostRecent = p4m3Slot(
            slotNumber: 2,
            lastActiveHLC: HLC.zero,
            claimedAt: now
        )

        // Slot 3: heartbeated-active — non-zero lastActiveHLC 1 day ago (within 30-day window).
        let oneDayMs = Int64(24 * 60 * 60 * 1000)
        let heartbeatedActive = p4m3Slot(
            slotNumber: 3,
            lastActiveHLC: HLC(physicalTime: nowMs - oneDayMs, logicalCount: 0, nodeID: 3),
            claimedAt: Date().addingTimeInterval(-30 * 24 * 60 * 60)
        )

        // evictionCandidate on a 3-slot table: only the old ghost qualifies.
        let tableThree    = SlotTable(slots: [ghostOld, ghostRecent, heartbeatedActive])
        let candidate     = tableThree.evictionCandidate(now: now)
        #expect(candidate?.slot == 1,
                "only the old ghost (slot 1) qualifies; recent ghost and heartbeated-active are not eligible")

        // Full registry (15 slots): claimSlot returns the old ghost as the candidate.
        var allSlots = [ghostOld, ghostRecent, heartbeatedActive]
        for n in 4...15 {
            allSlots.append(p4m3Slot(slotNumber: n, lastActiveHLC: HLC.zero, claimedAt: now))
        }
        let fullTable = SlotTable(slots: allSlots)
        let decision  = fullTable.claimSlot(for: UUID(), preferring: nil, now: { now })
        guard case .evictionCandidate(let evictee) = decision else {
            Issue.record("expected evictionCandidate in full registry, got \(decision)")
            return
        }
        #expect(evictee.slot == 1,
                "ghost fast-path in full registry must select the old ghost (slot 1)")

        // No candidate when only heartbeated-active + recent ghost.
        let tableNoCandidate = SlotTable(slots: [heartbeatedActive, ghostRecent])
        let noCandidate      = tableNoCandidate.evictionCandidate(now: now)
        #expect(noCandidate == nil,
                "heartbeated-active + recent ghost → no eviction candidate")

        // Heartbeated-stale: beyond 30-day long-inactivity window → evictable (slow path).
        let thirtyFiveDaysMs = Int64(35 * 24 * 60 * 60 * 1000)
        let heartbeatedStale = p4m3Slot(
            slotNumber: 7,
            lastActiveHLC: HLC(physicalTime: nowMs - thirtyFiveDaysMs, logicalCount: 0, nodeID: 7),
            claimedAt: Date().addingTimeInterval(-35 * 24 * 60 * 60)
        )
        let tableStale    = SlotTable(slots: [heartbeatedStale, ghostRecent])
        let staleCandidate = tableStale.evictionCandidate(now: now)
        #expect(staleCandidate?.slot == 7,
                "heartbeated slot beyond 30-day window qualifies via long-inactivity slow path")
    }
}
