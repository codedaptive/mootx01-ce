import Foundation
import Testing
@testable import LocusKit

extension ConsolidationTransactionTests {
    // MARK: - constituentIDsForVagueItem round-trip

    @Test("constituentIDsForVagueItem returns empty for non-vague item (no tunnels)")
    func constituentIDs_emptyForNonVague() async throws {
        let (store, url) = try await makeStore()
        let d = episodicDrawer(id: "nv-1")
        try await store.addDrawer(d, now: TestInstant.now)
        let ids = try await store.constituentIDsForVagueItem(vagueDrawerID: d.id)
        #expect(ids.isEmpty)
    }

    @Test("constituentIDsForVagueItem returns correct IDs after consolidation")
    func constituentIDs_roundTrip() async throws {
        let (store, url) = try await makeStore()
        let d1 = episodicDrawer(id: "rt-c1")
        let d2 = episodicDrawer(id: "rt-c2")
        let d3 = episodicDrawer(id: "rt-c3")
        let d4 = episodicDrawer(id: "rt-c4")
        try await store.addDrawer(d1, now: TestInstant.now)
        try await store.addDrawer(d2, now: TestInstant.now)
        try await store.addDrawer(d3, now: TestInstant.now)
        try await store.addDrawer(d4, now: TestInstant.now)
        let vague = vagueDrawer(id: "rt-v1")
        try await store.consolidateTransactionally(
            vagueDrawer: vague,
            constituentIDs: [d1.id, d2.id, d3.id, d4.id],
            addedBy: "newton",
            now: t(1_700_002_000)
        )
        let ids = try await store.constituentIDsForVagueItem(vagueDrawerID: vague.id)
        #expect(ids.count == 4)
        #expect(Set(ids) == Set([d1.id, d2.id, d3.id, d4.id]))
    }
}
