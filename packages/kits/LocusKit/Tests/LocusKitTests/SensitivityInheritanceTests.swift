// SensitivityInheritanceTests.swift
//
// Sensitivity inheritance (§D.1, §D.2) at the LocusKit layer:
//
//   - consolidateTransactionally stamps each _consolidated_from tunnel with
//     max(vague, constituent) adjective sensitivity (bits 6–11, cookbook §2.3).
//   - foldInTransactionally stamps the supersedes tunnel with max(v2, prior
//     vague item) tier and each _consolidated_from tunnel with max(v2,
//     constituent) tier.
//   - propose stamps the proposal's own adjectiveBitmap bits 6–11 with the
//     target drawer's adjective sensitivity (§D.2).
//
// All tests operate at the DrawerStore / Estate layer; no GLK required.

import Foundation
import Testing
import SubstrateKernel
@testable import LocusKit

@Suite("SensitivityInheritanceTests — tunnel stamp + proposal stamp (§D.1, §D.2)", .scratchDirectory)
struct SensitivityInheritanceTests {

    // MARK: - Fixture helpers

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    private func makeTempURL() -> URL {
        let name = "locuskit-sensitest-\(UUID().uuidString).sqlite"
        return TestScratch.directory.appendingPathComponent(name)
    }

    func makeStore() async throws -> (DrawerStore, URL) {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        return (store, url)
    }

    /// Create a plain episodic drawer with a given adjective sensitivity.
    func episodicDrawer(id: String, sensitivity: AdjectiveSensitivity) -> Drawer {
        let adjBitmap = BitField.writeField(
            Int64(sensitivity.rawValue), into: 0, shift: 6, width: 6)
        return Drawer(
            id: TestStorage.tid(id),
            content: "episodic content \(id)",
            parentNodeId: "test-parent",
            addedBy: "newton",
            filedAt: t(1_700_000_000),
            embeddingModelID: "test-model-v1",
            adjectiveBitmap: adjBitmap
        )
    }

    /// Create a vague drawer with isVague (bit 20) set and a given sensitivity.
    func vagueDrawer(id: String, sensitivity: AdjectiveSensitivity) -> Drawer {
        let adjBitmap = BitField.writeField(
            Int64(sensitivity.rawValue), into: 0, shift: 6, width: 6)
        return Drawer(
            id: TestStorage.tid(id),
            content: "vague summary \(id)",
            parentNodeId: "test-parent",
            addedBy: "newton",
            filedAt: t(1_700_001_000),
            embeddingModelID: "test-model-v1",
            adjectiveBitmap: adjBitmap,
            operationalBitmap: DrawerFeatureFlags.isVague.rawValue
        )
    }

    // MARK: - Privacy marks inherit on fold-in (LOCUSKIT_SPEC § operationalBitmap bit 30)

    /// A fold-in v2 must carry bit 30 when the prior vague item does, even when
    /// no constituent does.
    @Test("foldInTransactionally refuses a v2 without the prior vague item's vault-class bit 30")
    func foldIn_requiresPriorVaultClass() async throws {
        let (store, url) = try await makeStore()
        let d1 = episodicDrawer(id: "fv-d1", sensitivity: .normal)
        let d2 = episodicDrawer(id: "fv-d2", sensitivity: .normal)
        let d3 = episodicDrawer(id: "fv-d3", sensitivity: .normal)
        for d in [d1, d2, d3] { try await store.addDrawer(d, now: TestInstant.now) }
        let vault = DrawerFeatureFlags.isVaultClass.rawValue
        let vague = DrawerFeatureFlags.isVague.rawValue
        let v1 = Drawer(id: TestStorage.tid("fv-v1"), content: "vague v1", parentNodeId: "test-parent", addedBy: "newton",
                        filedAt: t(1_700_001_000), embeddingModelID: "test-model-v1", operationalBitmap: vague | vault)
        try await store.consolidateTransactionally(vagueDrawer: v1, constituentIDs: [d1.id, d2.id, d3.id],
                                                   addedBy: "newton", now: t(1_700_002_000))
        func v2(_ id: String, _ op: Int64) -> Drawer {
            Drawer(id: TestStorage.tid(id), content: "vague v2", parentNodeId: "test-parent", addedBy: "newton",
                   filedAt: t(1_700_003_000), embeddingModelID: "test-model-v1", operationalBitmap: op,
                   lineageID: v1.lineageID)
        }
        await #expect(throws: LocusKitError.self) {
            try await store.foldInTransactionally(vagueV2: v2("fv-v2a", vague), priorVagueID: v1.id,
                enlargedConstituentIDs: [d1.id, d2.id, d3.id], addedBy: "newton", now: t(1_700_004_000))
        }
        let marked = v2("fv-v2b", vague | vault)
        try await store.foldInTransactionally(vagueV2: marked, priorVagueID: v1.id,
            enlargedConstituentIDs: [d1.id, d2.id, d3.id], addedBy: "newton", now: t(1_700_004_000))
        #expect(try await store.getDrawer(id: marked.id)?.isVaultClass == true)
    }
}
