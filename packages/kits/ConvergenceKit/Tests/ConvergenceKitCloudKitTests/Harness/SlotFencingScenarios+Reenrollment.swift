// SlotFencingScenarios+Reenrollment.swift
//
// SlotFencingScenarios (3c) and (5): a two-estate push after an epoch bump
// re-enrolls, converges, and keeps LWW ordering the same on both estates.

@testable import ConvergenceKitCloudKitTestSupport
import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

/// Extract the HLC nodeID from bits 3–0 of a CKRecord `moot_sync_hlc` field value.
/// Applies to CKRecords where moot_sync_hlc = CKRecordMapping.packed(hlc).
/// Layout (CKRecordMapping.packed): physical 48 | logical 12 | node 4.
/// This is a DIFFERENT layout from HLC.packed — the nodeID is in the low 4 bits.
private func ckRecordNodeIDOf(_ packedHLC: Int64) -> Int {
    Int(UInt64(bitPattern: packedHLC) & 0xF)
}

extension SlotFencingScenarios {

    // ─────────────────────────────────────────────────────────────────────────
    // Scenario 3c: Engine integration — auto-reenroll on push, B converges
    // ─────────────────────────────────────────────────────────────────────────

    /// Full two-estate integration test for the reenroll flow:
    ///   1. Estate A writes 3 rows (queued in outbox, not yet pushed).
    ///   2. A's slot is "evicted" in the shared cloud (epoch bumped by a third device).
    ///   3. A's push(): EpochFence fires reenrollRequired → engine auto-reenrolls
    ///      (claims new slot, remints outbox) → push completes without error.
    ///   4. B pulls and receives all 3 rows from A.
    ///   5. All pushed CKRecords carry A's NEW slot nodeID in moot_sync_hlc.
    @Test("(3c) integration: epoch bump → push auto-reenrolls → B converges; pushed records carry new nodeID")
    func reenrollAndConvergeViaEngine() async throws {
        let fixture = try await TwoEstateFixture.make()
        // Writes stay queued until the scenario pushes: no automatic drain.
        await fixture.detachAutomaticPush()

        // Capture A's initial slot identity (set during enable()).
        guard let identA = await fixture.engineA.stateActor.currentIdentity else {
            Issue.record("estate A must have a slot identity after enable()")
            return
        }
        let oldSlotA = identA.slot

        // Write 3 rows on A; they land in A's outbox under oldSlotA's nodeID.
        let rowIDs = (0..<3).map { _ in UUID() }
        for rowID in rowIDs {
            try await fixture.writeA(row: [
                "id":    .uuid(rowID),
                "title": .text("pre-eviction"),
                "value": .int(99)
            ])
        }

        // Simulate eviction: bump A's slot epoch in the shared cloud.
        // A's next EpochFence.heartbeat will see a mismatch → reenrollRequired.
        await fixture.bumpSlotEpoch(slot: oldSlotA, to: identA.epoch + 1)

        // A pushes: EpochFence → reenrollRequired → engine reenrolls (new slot,
        // remints outbox) → push proceeds with reminted records. Must not throw.
        _ = try await fixture.engineA.push()

        // B pulls A's 3 reminted records.
        _ = try await fixture.engineB.pull()

        // Convergence: all 3 rows must be visible on B.
        for rowID in rowIDs {
            let onB = try await fixture.queryB(id: rowID)
            #expect(onB != nil, "row \(rowID) must be visible on B after pull (convergence)")
        }

        // Re-enrollment: A must now hold a DIFFERENT slot (old slot was evicted).
        guard let newIdentA = await fixture.engineA.stateActor.currentIdentity else {
            Issue.record("estate A must still have an identity after reenroll")
            return
        }
        #expect(newIdentA.slot != oldSlotA,
                "A must have a new slot after reenroll (old slot was evicted)")
        let newSlotA = newIdentA.slot

        // nodeID correctness: all pushed data records must carry A's new slot nodeID.
        // After reenroll, the engine generates HLCs with newSlotA's nodeID; reminted
        // outbox entries — and therefore pushed CKRecords — carry that nodeID.
        let cloudRecords = await fixture.allCloudDataRecords()
        #expect(!cloudRecords.isEmpty, "cloud must have data records after A's push")
        for record in cloudRecords {
            // CKRecord moot_sync_hlc uses CKRecordMapping.packed() layout (48|12|4),
            // NOT HLC.packed layout (8|16|40). nodeID lives in the low 4 bits.
            let packed = (record[SyncMetadataField.hlc] as? NSNumber)?.int64Value ?? 0
            let recordNID = ckRecordNodeIDOf(packed)
            #expect(recordNID == newSlotA,
                    "cloud record \(record.recordID.recordName): expected nodeID \(newSlotA), got \(recordNID)")
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Scenario 5: Ordering soundness after evict+reclaim
    // ─────────────────────────────────────────────────────────────────────────

    /// After re-enrollment, LWW comparisons on the old identity's historical writes
    /// must resolve identically on both estates. Estate A's post-re-enroll write
    /// (T3, clock advanced +20s) must beat B's earlier stale write (T2) on BOTH
    /// estates — identical final state, no divergence.
    ///
    /// Sequence:
    ///   A writes v1 (T1) → both estates sync (baseline).
    ///   B writes stale v2 (T2, not yet pushed).
    ///   A's slot is evicted; A's clock advances +20 s → T3 > T2 guaranteed.
    ///   A writes v3 (T3, post-clock-advance).
    ///   A pushes: auto-reenrolls, remints, pushes v3 under new nodeID.
    ///   B pushes stale v2: CloudZoneFake HLC-aware merge discards it (T2 < T3).
    ///   Both estates pull → sync-meta must be identical.
    @Test("(5) ordering soundness: post-re-enroll write (T3) beats stale B write (T2) on both estates")
    func orderingSoundnessAfterEvictReclaim() async throws {
        let fixture  = try await TwoEstateFixture.make()
        // Writes stay queued until the scenario pushes: no automatic drain.
        await fixture.detachAutomaticPush()
        let sharedID = UUID()

        // Baseline: A writes v1, both estates sync.
        try await fixture.writeA(row: [
            "id":    .uuid(sharedID),
            "title": .text("v1-from-A"),
            "value": .int(1)
        ])
        _ = try await fixture.engineA.push()
        _ = try await fixture.engineB.pull()
        let onB_initial = try await fixture.queryB(id: sharedID)
        #expect(onB_initial != nil, "B must have A's v1 write after initial sync")

        // Capture A's slot before eviction.
        guard let identA = await fixture.engineA.stateActor.currentIdentity else {
            Issue.record("estate A must have an identity before eviction")
            return
        }

        // B writes stale v2 at T2 (before A's clock advance). Not pushed yet.
        try await fixture.writeB(row: [
            "id":    .uuid(sharedID),
            "title": .text("v2-stale-from-B"),
            "value": .int(2)
        ])

        // Evict A's slot; advance A's HLC generator +20 s → T3 = wallClock + 20s > T2.
        await fixture.bumpSlotEpoch(slot: identA.slot, to: identA.epoch + 1)
        await fixture.engineA.stateActor.advanceClock(by: 20_000)

        // A writes v3 at T3 (post-clock-advance, strictly higher HLC than B's v2).
        try await fixture.writeA(row: [
            "id":    .uuid(sharedID),
            "title": .text("v3-final-from-A"),
            "value": .int(3)
        ])

        // A pushes: auto-reenrolls, remints outbox, pushes v3 (T3) under new nodeID.
        _ = try await fixture.engineA.push()

        // B pushes stale v2 (T2): CloudZoneFake HLC-aware merge discards it (T2 < T3).
        _ = try await fixture.engineB.push()

        // Both estates pull to reach final converged state.
        _ = try await fixture.engineA.pull()
        _ = try await fixture.engineB.pull()

        // One more round to settle any in-flight state.
        _ = try await fixture.engineA.push()
        _ = try await fixture.engineB.push()
        _ = try await fixture.engineA.pull()
        _ = try await fixture.engineB.pull()

        // Ordering soundness: both estates must show A's v3 (highest HLC = T3).
        let onA_final = try await fixture.queryA(id: sharedID)
        let onB_final = try await fixture.queryB(id: sharedID)

        #expect(onA_final?["title"] == .text("v3-final-from-A"),
                "A must show the post-re-enroll write (T3 = highest HLC wins LWW)")
        #expect(onB_final?["title"] == .text("v3-final-from-A"),
                "B must also show A's post-re-enroll write (LWW resolves identically on both estates)")

        // Definitive convergence proof: sync-meta tables must be identical.
        try await fixture.assertSyncMetaMatch(table: "items")
    }
}
