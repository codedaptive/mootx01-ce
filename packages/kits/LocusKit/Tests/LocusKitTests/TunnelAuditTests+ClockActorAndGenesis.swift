import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit
@testable import SubstrateLib

// Clock, actor and genesis, part of TunnelAuditTests.
extension TunnelAuditTests {

    // MARK: - Clock, actor and genesis

    @Test("actor_clock_and_stamped_genesis", arguments: ["InMemory", "SQLite"])
    func actor_clock_and_stamped_genesis(_ backend: String) async throws {
        // The injected generator starts at physical 0, so the physical time of each stamp is the
        // call's own `now`, not the instant a top-mode store would seed with.
        let h = try await makeHarness(backend, hlc: HLCGenerator(nodeID: 7), endpointTier: .elevated)
        let id = TestStorage.tid("genesis")

        let stored = try await h.store.addTunnelAudited(
            tunnel(id, sourceDrawerID: h.endpoint.id), changedBy: "clock-actor", now: at(500))

        #expect(stored.adjectiveSensitivity == .elevated, "the endpoint's tier is stamped into the stored row")
        let genesis = try #require(try await auditEvents(h.base, id).first)
        #expect(genesis.actor == "clock-actor", "the actor is the changedBy argument")
        #expect(genesis.hlc == HLC(physicalTime: EpochMillis.from(at(500)), logicalCount: 0, nodeID: 7),
                "the HLC ticks from the call's now")
        #expect(genesis.beforeBitmaps == nil, "an insert carries no prior bitmaps")
        #expect(genesis.beforeLatticeAnchor == nil, "an insert carries no prior anchor")
        #expect(genesis.afterLatticeAnchor.isNull, "an insert carries the null anchor")
        #expect(genesis.afterBitmaps.adjective == stored.adjectiveBitmap,
                "the genesis event records the stamped adjective bitmap")
        #expect(genesis.afterBitmaps.operational == stored.operationalBitmap)
        #expect(genesis.afterBitmaps.provenance == stored.provenanceBitmap)

        let retiredID = TestStorage.tid("genesis-retired")
        try await h.store.addTunnel(tunnel(retiredID, operational: Tunnel.isRetiredBit))
        _ = try await h.store.unretireTunnelAudited(id: retiredID, changedBy: "unretire-actor", now: at(600))

        let mutate = try #require(try await auditEvents(h.base, retiredID).first)
        #expect(mutate.actor == "unretire-actor", "the unretire actor is the changedBy argument")
        #expect(mutate.hlc == HLC(physicalTime: EpochMillis.from(at(600)), logicalCount: 0, nodeID: 7),
                "the unretire HLC ticks from its own now")
    }
}
