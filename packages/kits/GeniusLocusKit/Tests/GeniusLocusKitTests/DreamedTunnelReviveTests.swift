import Testing
import Foundation
import LocusKit
@testable import GeniusLocusKit

/// R-284: the GeniusLocusKit dream sink revives the pair's retired dreamed
/// tunnel under the same id, audited, with no new row; a declared tunnel or a
/// live dreamed tunnel for the pair blocks the revival. The entry point is
/// `writeDreamedTunnels(in:_:limit:changedBy:now:)`, the GLK method
/// NeuronKit's `EstateDreamingSink` calls for the dreaming daemon.
/// Twin of `rust/tests/dreamed_tunnel_sink_tests.rs`.
@Suite("GLK dream sink: revive (R-284)")
struct DreamedTunnelReviveTests: DreamedTunnelSinkSuite {

    // Gate 2: OMEGA retires the dreamed tunnel; a later gated co-recall clears
    // the retired bit on the same id through unretire, audited, with no new row.
    @Test("a retired dreamed tunnel is revived under the same id, audited, no duplicate")
    func retiredDreamedTunnelIsRevived() async throws {
        let (kit, handle, estate) = try await openEstate()
        let a = try await drawer(kit, handle, "alpha")
        let b = try await drawer(kit, handle, "beta")
        let first = UUID()
        _ = try await kit.writeDreamedTunnels(
            in: handle, [gated(a, b, id: first)], limit: 10, changedBy: "dreaming-daemon", now: Self.now)
        try await kit.retireTunnel(
            in: handle, id: first.uuidString, changedBy: "dreaming-daemon", now: Self.now)

        // The later co-recall arrives in the other endpoint order with a fresh id.
        let report = try await kit.writeDreamedTunnels(
            in: handle, [gated(b, a)], limit: 10, changedBy: "dreaming-daemon",
            now: Self.now.addingTimeInterval(60))

        #expect(report.outcomes == [.revived(tunnelID: first.uuidString)])
        let pair = try await tunnels(for: a, b, in: estate)
        #expect(pair.map(\.id) == [first.uuidString])
        #expect(pair.first?.isRetired == false)
        #expect(pair.first?.isDreamed == true)
        let trail = try await estate.auditTrail(rowID: first.uuidString)
        #expect(trail.map(\.verb) == ["capture", "mutate"])
        let revival = try #require(trail.last)
        #expect(revival.reason == nil)
        let before = try #require(revival.beforeBitmaps)
        #expect(before.operational & Tunnel.isRetiredBit != 0)
        #expect(revival.afterBitmaps.operational & Tunnel.isRetiredBit == 0)
        #expect(before.adjective == revival.afterBitmaps.adjective)
        #expect(before.provenance == revival.afterBitmaps.provenance)
        #expect(before.operational ^ revival.afterBitmaps.operational == Tunnel.isRetiredBit)
    }

    @Test("a declared tunnel blocks revival of a retired dreamed tunnel")
    func declaredTunnelBlocksRevivalOfRetiredDreamed() async throws {
        let (kit, handle, estate) = try await openEstate()
        let a = try await drawer(kit, handle, "alpha")
        let b = try await drawer(kit, handle, "beta")
        let retired = try await estate.addTunnelAudited(Tunnel(
            id: "00000000-0000-0000-0000-00000000000A",
            sourceWing: "w", sourceRoom: "dream-room", sourceDrawerId: a,
            targetWing: "w", targetRoom: "dream-room", targetDrawerId: b,
            label: "co-recall", operationalBitmap: Tunnel.isRetiredBit,
            provenanceBitmap: Tunnel.isDreamedBit, addedBy: "dreaming-daemon", filedAt: Self.now),
            changedBy: "dreaming-daemon", now: Self.now)
        let declared = try await estate.addTunnelAudited(Tunnel(
            id: "00000000-0000-0000-0000-00000000000C",
            sourceWing: "w", sourceRoom: "dream-room", sourceDrawerId: b,
            targetWing: "w", targetRoom: "dream-room", targetDrawerId: a,
            label: "declared", addedBy: "user", filedAt: Self.now.addingTimeInterval(60)),
            changedBy: "user", now: Self.now.addingTimeInterval(60))
        let auditBefore = try await auditCount(kit, handle)

        let report = try await kit.writeDreamedTunnels(
            in: handle, [gated(a, b)], limit: 10, changedBy: "dreaming-daemon",
            now: Self.now.addingTimeInterval(120))

        #expect(report.outcomes == [.declaredTunnelPresent(tunnelID: declared.id)])
        #expect(try await estate.getTunnel(id: retired.id) == retired)
        #expect(try await estate.getTunnel(id: retired.id)?.isRetired == true)
        #expect(try await estate.getTunnel(id: declared.id) == declared)
        #expect(try await tunnels(for: a, b, in: estate).count == 2)
        #expect(try await auditCount(kit, handle) == auditBefore)
    }

    @Test("a live dreamed tunnel blocks revival of a retired dreamed tunnel")
    func liveDreamedTunnelBlocksRevivalOfRetiredDreamed() async throws {
        let (kit, handle, estate) = try await openEstate()
        let a = try await drawer(kit, handle, "alpha")
        let b = try await drawer(kit, handle, "beta")
        let retired = try await estate.addTunnelAudited(Tunnel(
            id: "00000000-0000-0000-0000-00000000000A",
            sourceWing: "w", sourceRoom: "dream-room", sourceDrawerId: a,
            targetWing: "w", targetRoom: "dream-room", targetDrawerId: b,
            label: "co-recall", operationalBitmap: Tunnel.isRetiredBit,
            provenanceBitmap: Tunnel.isDreamedBit, addedBy: "dreaming-daemon", filedAt: Self.now),
            changedBy: "dreaming-daemon", now: Self.now)
        let live = try await estate.addTunnelAudited(Tunnel(
            id: "00000000-0000-0000-0000-00000000000C",
            sourceWing: "w", sourceRoom: "dream-room", sourceDrawerId: b,
            targetWing: "w", targetRoom: "dream-room", targetDrawerId: a,
            label: "co-recall", provenanceBitmap: Tunnel.isDreamedBit,
            addedBy: "dreaming-daemon", filedAt: Self.now.addingTimeInterval(60)),
            changedBy: "dreaming-daemon", now: Self.now.addingTimeInterval(60))
        let auditBefore = try await auditCount(kit, handle)

        let report = try await kit.writeDreamedTunnels(
            in: handle, [gated(a, b)], limit: 10, changedBy: "dreaming-daemon",
            now: Self.now.addingTimeInterval(120))

        #expect(report.outcomes == [.dreamedTunnelPresent(tunnelID: live.id)])
        #expect(try await estate.getTunnel(id: retired.id) == retired)
        #expect(try await estate.getTunnel(id: retired.id)?.isRetired == true)
        #expect(try await estate.getTunnel(id: live.id) == live)
        #expect(try await tunnels(for: a, b, in: estate).count == 2)
        #expect(try await auditCount(kit, handle) == auditBefore)
    }
}
