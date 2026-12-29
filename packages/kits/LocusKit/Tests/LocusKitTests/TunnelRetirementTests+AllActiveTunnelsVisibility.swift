// TunnelRetirementTests+AllActiveTunnelsVisibility.swift: the allActiveTunnels visibility tests of TunnelRetirementTests.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension TunnelRetirementTests {

    // MARK: - allActiveTunnels visibility tests

    @Test("allActiveTunnels excludes retired tunnels")
    func allActiveTunnelsExcludesRetired() async throws {
        let estate = try await makeEstate()
        let dreamed = dreamedTunnel(id: "t-d1", sourceWing: "a", targetWing: "b")
        let declared = declaredTunnel(id: "t-c1", sourceWing: "c", targetWing: "d")
        try await estate.store.addTunnel(dreamed)
        try await estate.store.addTunnel(declared)

        // Retire the dreamed tunnel.
        try await estate.store.retireTunnel(id: "t-d1", changedBy: "bilby", now: Date())

        let active = try await estate.store.allActiveTunnels()
        #expect(active.count == 1, "retired tunnel must be excluded from allActiveTunnels")
        #expect(active.first?.id == "t-c1")
    }

    @Test("allActiveTunnels returns all tunnels when none are retired")
    func allActiveTunnelsReturnsAllWhenNoneRetired() async throws {
        let estate = try await makeEstate()
        try await estate.store.addTunnel(dreamedTunnel(id: "d1"))
        try await estate.store.addTunnel(declaredTunnel(id: "d2"))

        let active = try await estate.store.allActiveTunnels()
        #expect(active.count == 2)
    }

    @Test("allActiveTunnels returns empty when all tunnels are retired")
    func allActiveTunnelsEmptyWhenAllRetired() async throws {
        let estate = try await makeEstate()
        try await estate.store.addTunnel(dreamedTunnel(id: "d1"))
        try await estate.store.retireTunnel(id: "d1", changedBy: "bilby", now: Date())

        let active = try await estate.store.allActiveTunnels()
        #expect(active.isEmpty)
    }

    @Test("allTunnels returns retired tunnels (full-history view)")
    func allTunnelsIncludesRetired() async throws {
        let estate = try await makeEstate()
        try await estate.store.addTunnel(dreamedTunnel(id: "t-r1"))
        try await estate.store.retireTunnel(id: "t-r1", changedBy: "bilby", now: Date())

        let all = try await estate.store.allTunnels()
        #expect(all.count == 1, "allTunnels must include retired tunnels for audit access")
        #expect(all.first?.isRetired == true)
    }

    @Test("un-retire restores tunnel to allActiveTunnels")
    func unretireRestoresToActive() async throws {
        let estate = try await makeEstate()
        try await estate.store.addTunnel(dreamedTunnel(id: "t-rev1"))
        let now = Date()
        try await estate.store.retireTunnel(id: "t-rev1", changedBy: "bilby", now: now)
        #expect((try await estate.store.allActiveTunnels()).isEmpty)

        try await estate.store.unretireTunnel(id: "t-rev1", changedBy: "bilby", now: now)
        let active = try await estate.store.allActiveTunnels()
        #expect(active.count == 1, "unretired tunnel must re-appear in allActiveTunnels")
    }

    @Test("retirement does not disturb other operational bitmap bits")
    func retirementPreservesOtherBits() async throws {
        let estate = try await makeEstate()
        // Encode direction=bidirectional (raw 1, lives in bits 0-2) and
        // lifecycle=proposed (raw 1, lives in bits 3-5 → 1 << 3 = 8).
        // operationalBitmap = 0b001 (direction) | 0b001_000 (lifecycle) = 0b001001 = 9.
        let bidirectionalBits: Int64 = 1         // bits 0-2 = 1 → TunnelDirection.bidirectional
        let proposedBits: Int64 = 1 << 3         // bits 3-5 = 1 → TunnelLifecycle.proposed
        let t = Tunnel(
            id: "t-bits-test",
            sourceWing: "s", sourceRoom: "r", sourceDrawerId: nil,
            targetWing: "t", targetRoom: "r", targetDrawerId: nil,
            label: "bits", kind: .references,
            adjectiveBitmap: 0,
            operationalBitmap: bidirectionalBits | proposedBits,
            provenanceBitmap: 0,
            addedBy: "bilby", filedAt: Date(timeIntervalSinceReferenceDate: 0),
            tombstonedAt: nil, removedByBatch: nil, orderKey: nil
        )
        try await estate.store.addTunnel(t)

        let now = Date()
        try await estate.store.retireTunnel(id: "t-bits-test", changedBy: "bilby", now: now)
        let fetched = try await estate.store.getTunnel(id: "t-bits-test")!

        // bit 13 should now be set; existing direction/lifecycle bits must be preserved.
        #expect(fetched.isRetired)
        #expect(fetched.direction == .bidirectional, "direction bits must be preserved by retirement")
        #expect(fetched.lifecycle == .proposed, "lifecycle bits must be preserved by retirement")
    }
}
