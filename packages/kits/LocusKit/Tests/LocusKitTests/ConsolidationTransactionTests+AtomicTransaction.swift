import Foundation
import Testing
@testable import LocusKit

extension ConsolidationTransactionTests {
    // MARK: - AC-5: atomic transaction correctness

    @Test("AC-5: consolidateTransactionally creates _consolidated_from tunnels (source=vague, target=constituent)")
    func consolidate_createsConsolidatedFromTunnels() async throws {
        let (store, url) = try await makeStore()
        // Insert 3 constituents.
        let d1 = episodicDrawer(id: "t-c1")
        let d2 = episodicDrawer(id: "t-c2")
        let d3 = episodicDrawer(id: "t-c3")
        try await store.addDrawer(d1, now: TestInstant.now)
        try await store.addDrawer(d2, now: TestInstant.now)
        try await store.addDrawer(d3, now: TestInstant.now)
        let vague = vagueDrawer(id: "t-v1")
        try await store.consolidateTransactionally(
            vagueDrawer: vague,
            constituentIDs: [d1.id, d2.id, d3.id],
            addedBy: "newton",
            now: t(1_700_002_000)
        )
        // Round-trip: constituentIDsForVagueItem should return the 3 IDs.
        let ids = try await store.constituentIDsForVagueItem(vagueDrawerID: vague.id)
        #expect(ids.count == 3, "must create exactly 3 _consolidated_from tunnels")
        #expect(Set(ids) == Set([d1.id, d2.id, d3.id]),
                "tunnel targets must be exactly the 3 constituent IDs")
    }

    @Test("AC-5: consolidateTransactionally sets representedByVague (bit 21) on every constituent")
    func consolidate_setsBit21OnConstituents() async throws {
        let (store, url) = try await makeStore()
        let d1 = episodicDrawer(id: "b-c1")
        let d2 = episodicDrawer(id: "b-c2")
        let d3 = episodicDrawer(id: "b-c3")
        try await store.addDrawer(d1, now: TestInstant.now)
        try await store.addDrawer(d2, now: TestInstant.now)
        try await store.addDrawer(d3, now: TestInstant.now)
        let vague = vagueDrawer(id: "b-v1")
        try await store.consolidateTransactionally(
            vagueDrawer: vague,
            constituentIDs: [d1.id, d2.id, d3.id],
            addedBy: "newton",
            now: t(1_700_002_000)
        )
        // Each constituent must have bit 21 set after consolidation.
        for cid in [d1.id, d2.id, d3.id] {
            let loaded = try await store.getDrawer(id: cid)
            #expect(loaded != nil)
            #expect(loaded?.representedByVague == true,
                    "constituent \(cid) must have bit-21 set after consolidation")
        }
    }

    @Test("AC-5: constituents' state is unchanged (still active) after consolidation")
    func consolidate_constituentStateUnchanged() async throws {
        let (store, url) = try await makeStore()
        let d1 = episodicDrawer(id: "s-c1")
        let d2 = episodicDrawer(id: "s-c2")
        let d3 = episodicDrawer(id: "s-c3")
        try await store.addDrawer(d1, now: TestInstant.now)
        try await store.addDrawer(d2, now: TestInstant.now)
        try await store.addDrawer(d3, now: TestInstant.now)
        let vague = vagueDrawer(id: "s-v1")
        try await store.consolidateTransactionally(
            vagueDrawer: vague,
            constituentIDs: [d1.id, d2.id, d3.id],
            addedBy: "newton",
            now: t(1_700_002_000)
        )
        // Constituents must remain active (state cluster A) — no supersession.
        // AC-5: "zero constituent lineages touched" by supersession.
        for cid in [d1.id, d2.id, d3.id] {
            let loaded = try await store.getDrawer(id: cid)
            #expect(loaded?.state == .active,
                    "constituent \(cid) state must remain .active after consolidation")
        }
    }
}
