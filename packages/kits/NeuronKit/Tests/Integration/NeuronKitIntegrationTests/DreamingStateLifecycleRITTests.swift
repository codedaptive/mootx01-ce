import Foundation
import GeniusLocusKit
import LocusKit
import Testing
@testable import NeuronKit

// RIT: NeuronKit's governor/THETA and manifest adapters join real GLK/LocusKit.
// Twin: rust/tests/integration/dreaming_state_lifecycle_rits.rs.
@Suite("Dreaming state across NeuronKit and the estate")
struct DreamingStateLifecycleRITTests {
    @Test func rit_unchanged_governor_tick_makes_no_dreaming_state_write() async throws {
        let estate = try await DreamStateEstate.open()
        let writes = DreamStateManifestWrites()
        let governor = dreamStateGovernor(estate, writes: writes)
        do {
            // First tick establishes the real cadence state and proves the
            // observer sees writes reaching the estate, not a disconnected fake.
            _ = await governor.tick(now: dreamStateNow)
            let before = try #require(try await estate.policyStore.loadDaemonState())
            let count = await writes.count
            #expect(count > 0)
            #expect(before.lastThetaRunAt == dreamStateNow)
            #expect(before.lastBetaRunAt == dreamStateNow)
            #expect(before.lastOmegaRunAt == dreamStateNow)
            let report = await governor.tick(now: dreamStateNow)
            #expect(!report.dreamingFired)
            #expect(try await estate.policyStore.loadDaemonState() == before)
            #expect(await writes.count == count)
        } catch {
            await governor.stop()
            try await estate.close()
            throw error
        }
        await governor.stop()
        try await estate.close()
    }

    @Test func rit_accepted_tunnel_settles_key_then_retirement_allows_reproposal() async throws {
        let estate = try await DreamStateEstate.open()
        do {
            let ids = try await estate.seedUsedPair()
            let key = ids.sorted().joined(separator: "|")
            let daemon = DreamingDaemon(
                reader: EstateDreamingReader(handle: estate.handle, kit: estate.kit),
                sink: EstateDreamingSink(handle: estate.handle, kit: estate.kit),
                policyStore: estate.policyStore,
                policy: DreamingPolicy(minSuccessRate: 0.1, minConfidence: 0.1, minAttempts: 1))
            let initial = try #require(try await daemon.runThetaCycle(now: dreamStateNow))
            #expect(initial.proposalsEmitted.count == 1)
            #expect(try await estate.policyStore.loadDaemonState()?.proposedKeys == [key])
            let firstProposals = try await estate.kit.recallProposals(estate.handle)
            #expect(firstProposals.count == 1)

            let tunnel = try await estate.kit.captureTunnel(estate.handle, TunnelCaptureFrame(
                sourceWing: "w", sourceRoom: "dream-state", targetWing: "w", targetRoom: "dream-state",
                label: "related", addedBy: "integration", sourceDrawerId: ids[0], targetDrawerId: ids[1],
                kind: .references, lifecycle: .proposed), now: dreamStateNow)
            let proposed = try #require(try await estate.kit.allTunnels(in: estate.handle).first)
            #expect(proposed.lifecycle == .proposed)
            try await estate.kit.settleTunnel(estate.handle, tunnelID: tunnel.id, accept: true,
                                            changedBy: "user", now: dreamStateNow.addingTimeInterval(1))
            let accepted = try #require(try await estate.kit.allActiveTunnels(in: estate.handle).first)
            #expect(accepted.id == tunnel.id && accepted.lifecycle == .active)

            let settled = try #require(try await daemon.runThetaCycle(now: dreamStateNow.addingTimeInterval(1)))
            #expect(settled.proposalsEmitted.isEmpty)
            #expect(settled.suppressedDuplicates == 1)
            #expect(try await estate.policyStore.loadDaemonState()?.proposedKeys == [])
            #expect(try await estate.kit.recallProposals(estate.handle).count == 1)

            try await estate.kit.retireTunnel(in: estate.handle, id: tunnel.id, changedBy: "user",
                                            now: dreamStateNow.addingTimeInterval(2))
            let retired = try #require(try await estate.kit.allTunnels(in: estate.handle).first)
            #expect(retired.id == tunnel.id && retired.isRetired)
            #expect(try await estate.kit.allActiveTunnels(in: estate.handle).isEmpty)
            let reproposed = try #require(try await daemon.runThetaCycle(now: dreamStateNow.addingTimeInterval(2)))
            #expect(reproposed.proposalsEmitted.count == 1)
            #expect(reproposed.suppressedDuplicates == 0)
            #expect(reproposed.proposalsEmitted.first?.target == ids.min())
            #expect(try await estate.policyStore.loadDaemonState()?.proposedKeys == [key])
            let proposals = try await estate.kit.recallProposals(estate.handle)
            #expect(proposals.count == 2)
            #expect(Set(proposals.map(\.id)).count == 2)
            #expect(Set(proposals.map(\.targetRowID)) == Set([try #require(ids.min())]))
        } catch {
            try await estate.close()
            throw error
        }
        try await estate.close()
    }
}
