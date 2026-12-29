import Foundation
import Testing
@testable import LocusKit

extension ConsolidationTransactionTests {
    // MARK: - AC-2: candidate pool shrinkage

    @Test("AC-2: drawersEligibleForConsolidation excludes vague items (bit 20) and absorbed constituents (bit 21)")
    func eligible_excludesVagueAndAbsorbed() async throws {
        let (store, url) = try await makeStore()
        // 5 plain drawers.
        let drawers = (1...5).map { episodicDrawer(id: "e-\($0)") }
        for d in drawers { try await store.addDrawer(d, now: TestInstant.now) }
        let vague = vagueDrawer(id: "e-v1")
        // Consolidate drawers 1-3 → they get bit-21; vague gets bit-20.
        try await store.consolidateTransactionally(
            vagueDrawer: vague,
            constituentIDs: [drawers[0].id, drawers[1].id, drawers[2].id],
            addedBy: "newton",
            now: t(1_700_002_000)
        )
        // Eligible pool: drawers 4 and 5 only (vague excluded by bit-20,
        // drawers 1-3 excluded by bit-21).
        let eligible = try await store.drawersEligibleForConsolidation(
            olderThan: t(1_700_003_000), limit: 100)
        #expect(eligible.count == 2,
                "only drawers 4 and 5 should be eligible; vague+absorbed excluded")
        let eligibleIds = Set(eligible.map { $0.id })
        #expect(eligibleIds.contains(drawers[3].id))
        #expect(eligibleIds.contains(drawers[4].id))
    }

    @Test("AC-2: drawersEligibleForConsolidation shrinkage equals absorbed count")
    func eligible_shrinkageEqualsAbsorbedCount() async throws {
        let (store, url) = try await makeStore()
        // 6 plain drawers.
        let drawers = (1...6).map { episodicDrawer(id: "sh-\($0)") }
        for d in drawers { try await store.addDrawer(d, now: TestInstant.now) }
        // Before consolidation: all 6 eligible.
        let beforeCount = try await store.drawersEligibleForConsolidation(
            olderThan: t(1_700_003_000), limit: 100).count
        #expect(beforeCount == 6)
        let vague = vagueDrawer(id: "sh-v1")
        // Consolidate drawers 1-4.
        try await store.consolidateTransactionally(
            vagueDrawer: vague,
            constituentIDs: [drawers[0].id, drawers[1].id, drawers[2].id, drawers[3].id],
            addedBy: "newton",
            now: t(1_700_002_000)
        )
        let afterCount = try await store.drawersEligibleForConsolidation(
            olderThan: t(1_700_003_000), limit: 100).count
        // Shrinkage = 4 absorbed. The vague item is also excluded (bit-20).
        // Remaining = 6 - 4 (absorbed) = 2 eligible.
        #expect(afterCount == 2)
        #expect(beforeCount - afterCount == 4,
                "shrinkage must equal the count of absorbed constituents (AC-2)")
    }
}
