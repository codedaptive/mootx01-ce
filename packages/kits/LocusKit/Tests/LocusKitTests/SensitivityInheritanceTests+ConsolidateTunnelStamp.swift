// SensitivityInheritanceTests+ConsolidateTunnelStamp.swift: the consolidateTransactionally tunnel stamp tests of SensitivityInheritanceTests.

import Foundation
import Testing
import SubstrateKernel
@testable import LocusKit

extension SensitivityInheritanceTests {

    // MARK: - consolidateTransactionally tunnel stamp

    @Test("consolidateTransactionally stamps _consolidated_from tunnels with max(vague, constituent) sensitivity")
    func consolidate_tunnelsCarryMaxSensitivity() async throws {
        let (store, url) = try await makeStore()

        // One normal constituent and one restricted constituent;
        // vague drawer is at normal. Tunnel to the restricted constituent
        // must carry restricted; tunnel to the normal constituent inherits
        // the vague tier (normal).
        let d1 = episodicDrawer(id: "d1", sensitivity: .normal)
        let d2 = episodicDrawer(id: "d2", sensitivity: .restricted)
        let d3 = episodicDrawer(id: "d3", sensitivity: .normal)
        for d in [d1, d2, d3] { try await store.addDrawer(d, now: TestInstant.now) }

        let vague = vagueDrawer(id: "v1", sensitivity: .normal)
        try await store.consolidateTransactionally(
            vagueDrawer: vague,
            constituentIDs: [d1.id, d2.id, d3.id],
            addedBy: "newton",
            now: t(1_700_002_000)
        )

        // Fetch all tunnels for this consolidation.
        let allTunnels = try await store.tunnelsTouching(vague.id)

        // Tunnel to the restricted constituent must carry restricted sensitivity.
        let tunnelToD2 = allTunnels.first { $0.targetDrawerId == d2.id }
        let t2 = try #require(tunnelToD2, "tunnel to restricted constituent must exist")
        #expect(t2.adjectiveSensitivity == .restricted,
                "tunnel to restricted constituent must carry .restricted tier")

        // Tunnel to normal constituent inherits vague tier (normal).
        let tunnelToD1 = allTunnels.first { $0.targetDrawerId == d1.id }
        let t1 = try #require(tunnelToD1, "tunnel to normal constituent must exist")
        #expect(t1.adjectiveSensitivity == .normal,
                "tunnel to normal constituent inherits vague tier (.normal)")
    }

    @Test("consolidateTransactionally: vague drawer elevated lifts all tunnel tiers to elevated")
    func consolidate_vagueElevatedLiftsAllTunnels() async throws {
        let (store, url) = try await makeStore()

        let d1 = episodicDrawer(id: "d1", sensitivity: .normal)
        let d2 = episodicDrawer(id: "d2", sensitivity: .normal)
        let d3 = episodicDrawer(id: "d3", sensitivity: .normal)
        for d in [d1, d2, d3] { try await store.addDrawer(d, now: TestInstant.now) }

        // Vague drawer stamped elevated (e.g. repair sweep scenario).
        let vague = vagueDrawer(id: "v1", sensitivity: .elevated)
        try await store.consolidateTransactionally(
            vagueDrawer: vague,
            constituentIDs: [d1.id, d2.id, d3.id],
            addedBy: "newton",
            now: t(1_700_002_000)
        )

        let allTunnels = try await store.tunnelsTouching(vague.id)
        // All three tunnels must carry elevated (from the vague drawer).
        let cfTunnels = allTunnels.filter { $0.label == "_consolidated_from" }
        #expect(cfTunnels.count == 3)
        for tun in cfTunnels {
            #expect(tun.adjectiveSensitivity == .elevated,
                    "vague drawer at .elevated must lift tunnel tier to .elevated")
        }
    }
}
