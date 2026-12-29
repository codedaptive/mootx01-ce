import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import Testing

@Suite("AutonomicGovernor graph analytics: tunnel retire alone reruns the handler", .serialized)
struct GovernorGraphAnalyticsTunnelRetireTests {

    @Test
    func graphAnalyticsRunsAgainAfterTunnelRetireOnly() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await makeGovernorEstate()
            let t0 = Date(timeIntervalSince1970: 5_000_000)
            let t600 = t0.addingTimeInterval(600)
            let t1200 = t0.addingTimeInterval(1_200)
            let tunnel = try await captureLinkedDrawers(kit, handle, now: t0)
            let log = GraphAnalyticsCallLog()
            let gov = AutonomicGovernor(
                kit: kit,
                handle: handle,
                baseTickMs: 0,
                graphAnalyticsIntervalMs: 600_000,
                graphCentralityIntervalMs: Int.max,
                preferenceIntervalMs: Int.max,
                topologyCadenceMs: Int.max,
                poolReduceCadenceMs: Int.max,
                graphAnalyticsHandler: { _, _, now in await log.record(now) },
                poolDirectory: nil,
                poolTableArtifactURL: nil,
                gcSweepIntervalMs: Int.max)

            do {
                let first = await gov.tick(now: t0)
                #expect(first.graphAnalyticsFired)
                try #require(await waitUntil {
                    guard await log.callCount() == 1 else { return false }
                    return await gov.inFlightDutyCount == 0
                })

                let unchanged = await gov.tick(now: t600)
                #expect(unchanged.graphAnalyticsFired)
                try #require(await waitUntil { await gov.inFlightDutyCount == 0 })
                #expect(await log.receivedNow == [t0])

                let before = try await kit.topologyChangeSignature(for: handle)
                let tunnelsBefore = try await kit.allTunnels(in: handle).count
                try await kit.retireTunnel(in: handle, id: tunnel.id, changedBy: "user", now: t600)
                let after = try await kit.topologyChangeSignature(for: handle)
                #expect(after != before)
                let auditAndTunnelRowsBefore = before.split(separator: ",").prefix(2)
                try #require(auditAndTunnelRowsBefore.count == 2)
                #expect(after.split(separator: ",").prefix(2) == auditAndTunnelRowsBefore)
                #expect(try await kit.allTunnels(in: handle).count == tunnelsBefore)

                let changed = await gov.tick(now: t1200)
                #expect(changed.graphAnalyticsFired)
            } catch {
                await gov.stop()
                throw error
            }
            await gov.stop()
            #expect(await log.receivedNow == [t0, t1200])
        }
    }

    private func captureLinkedDrawers(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, now: Date
    ) async throws -> Tunnel {
        var ids: [String] = []
        for content in ["harbor lantern", "orchard tide"] {
            ids.append(try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: "r", latticeAnchor: .udc("000"),
                addedBy: "user", embeddingModelID: "test-model", sensitivity: .normal, wing: "w"), now: now).id)
        }
        return try await kit.captureTunnel(handle, TunnelCaptureFrame(
            sourceWing: "w", sourceRoom: "r", targetWing: "w", targetRoom: "r",
            label: "declared", addedBy: "user", sourceDrawerId: ids[0], targetDrawerId: ids[1],
            kind: .references), now: now)
    }
}
