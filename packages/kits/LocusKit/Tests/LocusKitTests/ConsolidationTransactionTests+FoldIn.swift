import Foundation
import Testing
@testable import LocusKit

extension ConsolidationTransactionTests {
    // MARK: - foldInTransactionally (§5.1)

    @Test("foldInTransactionally sets representedByVague on new constituent and creates tunnel")
    func foldIn_setsBit21OnConstituent() async throws {
        let (store, _) = try await makeStore()
        let d1 = episodicDrawer(id: "fi-c1")
        let d2 = episodicDrawer(id: "fi-c2")
        let d3 = episodicDrawer(id: "fi-c3")
        let d4 = episodicDrawer(id: "fi-c4")
        try await store.addDrawer(d1, now: TestInstant.now)
        try await store.addDrawer(d2, now: TestInstant.now)
        try await store.addDrawer(d3, now: TestInstant.now)
        try await store.addDrawer(d4, now: TestInstant.now)
        let vague = vagueDrawer(id: "fi-v1")
        try await store.consolidateTransactionally(
            vagueDrawer: vague,
            constituentIDs: [d1.id, d2.id, d3.id],
            addedBy: "newton",
            now: t(1_700_002_000)
        )
        // Fold in a 4th constituent by regenerating the vague item in its lineage.
        let vagueV2 = Drawer(
            id: TestStorage.tid("fi-v2"), content: "enlarged vague summary",
            parentNodeId: vague.parentNodeId, addedBy: "newton",
            filedAt: t(1_700_003_000), embeddingModelID: "test-model-v1",
            operationalBitmap: DrawerFeatureFlags.isVague.rawValue, lineageID: vague.lineageID)
        try await store.foldInTransactionally(
            vagueV2: vagueV2,
            priorVagueID: vague.id,
            enlargedConstituentIDs: [d1.id, d2.id, d3.id, d4.id],
            addedBy: "newton",
            now: t(1_700_003_000)
        )
        let loaded = try await store.getDrawer(id: d4.id)
        #expect(loaded?.representedByVague == true,
                "folded-in constituent must have bit-21 set")
        let ids = try await store.constituentIDsForVagueItem(vagueDrawerID: vagueV2.id)
        #expect(ids.count == 4)
        #expect(Set(ids) == Set([d1.id, d2.id, d3.id, d4.id]),
                "foldInTransactionally must create tunnels to the full enlarged set")
        #expect(try await store.getDrawer(id: vague.id)?.state == .superseded)
    }

    @Test("foldInTransactionally rejects a prior that is not a vague item (bit 20 not set)")
    func foldIn_rejectsNonVagueTarget() async throws {
        let (store, _) = try await makeStore()
        let prior = episodicDrawer(id: "fir-prior")
        let constituents = (1...3).map { episodicDrawer(id: "fir-c\($0)") }
        for drawer in [prior] + constituents { try await store.addDrawer(drawer, now: TestInstant.now) }
        let vagueV2 = Drawer(
            id: TestStorage.tid("fir-v2"), content: "enlarged vague summary",
            parentNodeId: prior.parentNodeId, addedBy: "newton",
            filedAt: t(1_700_002_000), embeddingModelID: "test-model-v1",
            operationalBitmap: DrawerFeatureFlags.isVague.rawValue, lineageID: prior.lineageID)
        do {
            try await store.foldInTransactionally(
                vagueV2: vagueV2,
                priorVagueID: prior.id,
                enlargedConstituentIDs: constituents.map(\.id),
                addedBy: "newton",
                now: t(1_700_002_000)
            )
            Issue.record("fold-in must refuse a non-vague prior")
        } catch LocusKitError.invalidContent(let reason) {
            #expect(reason == "fold-in prior \(prior.id) is not a vague item")
        }
        #expect(try await store.getDrawer(id: vagueV2.id) == nil)
        #expect(try await store.getDrawer(id: prior.id)?.state == .active)
    }
}
