// SensitivityInheritanceTests+FoldInTunnelStamp.swift: the foldInTransactionally tunnel stamp tests of SensitivityInheritanceTests.

import Foundation
import Testing
import SubstrateKernel
@testable import LocusKit

extension SensitivityInheritanceTests {

    // MARK: - foldInTransactionally tunnel stamp

    @Test("foldInTransactionally supersedes tunnel carries max(v2, prior) sensitivity, here v2's")
    func foldIn_supersedesTunnelCarriesV2Sensitivity() async throws {
        let (store, url) = try await makeStore()

        // Baseline: 3 normal constituents, vague v1 at normal.
        let d1 = episodicDrawer(id: "d1", sensitivity: .normal)
        let d2 = episodicDrawer(id: "d2", sensitivity: .normal)
        let d3 = episodicDrawer(id: "d3", sensitivity: .normal)
        for d in [d1, d2, d3] { try await store.addDrawer(d, now: TestInstant.now) }
        let v1 = vagueDrawer(id: "v1", sensitivity: .normal)
        try await store.consolidateTransactionally(
            vagueDrawer: v1,
            constituentIDs: [d1.id, d2.id, d3.id],
            addedBy: "newton",
            now: t(1_700_002_000)
        )

        // A fourth elevated constituent folds in; v2 inherits its elevated tier
        // from the GLK builder.
        let d4 = episodicDrawer(id: "d4", sensitivity: .elevated)
        try await store.addDrawer(d4, now: TestInstant.now)
        // Share lineageID with v1 (required by foldInTransactionally).
        let v2WithLineage = Drawer(
            id: TestStorage.tid("v2"),
            content: "vague v2",
            parentNodeId: "test-parent",
            addedBy: "newton",
            filedAt: t(1_700_003_000),
            embeddingModelID: "test-model-v1",
            adjectiveBitmap: BitField.writeField(
                Int64(AdjectiveSensitivity.elevated.rawValue), into: 0, shift: 6, width: 6),
            operationalBitmap: DrawerFeatureFlags.isVague.rawValue,
            lineageID: v1.lineageID
        )
        try await store.foldInTransactionally(
            vagueV2: v2WithLineage,
            priorVagueID: v1.id,
            enlargedConstituentIDs: [d1.id, d2.id, d3.id, d4.id],
            addedBy: "newton",
            now: t(1_700_004_000)
        )

        // Supersedes tunnel must carry v2's elevated tier.
        let allTunnels = try await store.tunnelsTouching(v2WithLineage.id)
        let supersedesTun = allTunnels.first { $0.kind == .supersedes }
        let st = try #require(supersedesTun, "supersedes tunnel must exist")
        #expect(st.adjectiveSensitivity == .elevated,
                "supersedes tunnel must carry max(v2, prior) sensitivity: v2's .elevated")
    }

    @Test("foldInTransactionally _consolidated_from tunnels carry max(v2, constituent) sensitivity")
    func foldIn_cfTunnelsCarryMaxSensitivity() async throws {
        let (store, url) = try await makeStore()

        let d1 = episodicDrawer(id: "d1", sensitivity: .normal)
        let d2 = episodicDrawer(id: "d2", sensitivity: .restricted)
        let d3 = episodicDrawer(id: "d3", sensitivity: .normal)
        for d in [d1, d2, d3] { try await store.addDrawer(d, now: TestInstant.now) }
        let v1 = vagueDrawer(id: "v1", sensitivity: .normal)
        try await store.consolidateTransactionally(
            vagueDrawer: v1,
            constituentIDs: [d1.id, d2.id, d3.id],
            addedBy: "newton",
            now: t(1_700_002_000)
        )

        // v2 is at normal; constituent d2 is restricted → d2's tunnel must be restricted.
        let d4 = episodicDrawer(id: "d4", sensitivity: .normal)
        try await store.addDrawer(d4, now: TestInstant.now)
        let v2WithLineage = Drawer(
            id: TestStorage.tid("v2"),
            content: "vague v2",
            parentNodeId: "test-parent",
            addedBy: "newton",
            filedAt: t(1_700_003_000),
            embeddingModelID: "test-model-v1",
            operationalBitmap: DrawerFeatureFlags.isVague.rawValue,
            lineageID: v1.lineageID
        )
        try await store.foldInTransactionally(
            vagueV2: v2WithLineage,
            priorVagueID: v1.id,
            enlargedConstituentIDs: [d1.id, d2.id, d3.id, d4.id],
            addedBy: "newton",
            now: t(1_700_004_000)
        )

        let allTunnels = try await store.tunnelsTouching(v2WithLineage.id)
        let tunnelToD2 = allTunnels.first {
            $0.label == "_consolidated_from" && $0.targetDrawerId == d2.id
        }
        let t2 = try #require(tunnelToD2, "tunnel to restricted constituent must exist")
        #expect(t2.adjectiveSensitivity == .restricted,
                "_consolidated_from tunnel to restricted constituent must carry .restricted")

        let tunnelToD1 = allTunnels.first {
            $0.label == "_consolidated_from" && $0.targetDrawerId == d1.id
        }
        let t1 = try #require(tunnelToD1)
        #expect(t1.adjectiveSensitivity == .normal,
                "_consolidated_from tunnel to normal constituent carries .normal when v2 is normal")
    }
}
