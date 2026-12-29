import Testing
import Foundation
import LocusKit
@testable import GeniusLocusKit

/// R-284: among tied retired dreamed tunnels for a pair, the GeniusLocusKit
/// dream sink revives the earliest filed, then the smallest id, and leaves the
/// other retired and unchanged. The entry point is
/// `writeDreamedTunnels(in:_:limit:changedBy:now:)`, the GLK method
/// NeuronKit's `EstateDreamingSink` calls for the dreaming daemon.
/// Twin of `rust/tests/dreamed_tunnel_sink_tests.rs`.
@Suite("GLK dream sink: revive ties (R-284)")
struct DreamedTunnelReviveTieTests: DreamedTunnelSinkSuite {

    @Test("retired ties revive the earliest filed tunnel, then the smallest id")
    func retiredTieRevivesEarliestFiledThenSmallestID() async throws {
        for (largerFiledAt, expectedID) in [
            (Self.now, "00000000-0000-0000-0000-00000000000A"),
            (Self.now.addingTimeInterval(-60), "00000000-0000-0000-0000-00000000000B"),
        ] {
            let (kit, handle, estate) = try await openEstate()
            let a = try await drawer(kit, handle, "alpha")
            let b = try await drawer(kit, handle, "beta")
            // Insert the larger id first, in reverse endpoint order, to avoid
            // mistaking insertion order or direction for the selection rule.
            let larger = try await estate.addTunnelAudited(Tunnel(
                id: "00000000-0000-0000-0000-00000000000B",
                sourceWing: "w", sourceRoom: "dream-room", sourceDrawerId: b,
                targetWing: "w", targetRoom: "dream-room", targetDrawerId: a,
                label: "co-recall", operationalBitmap: Tunnel.isRetiredBit,
                provenanceBitmap: Tunnel.isDreamedBit, addedBy: "dreaming-daemon", filedAt: largerFiledAt),
                changedBy: "dreaming-daemon", now: Self.now)
            let smaller = try await estate.addTunnelAudited(Tunnel(
                id: "00000000-0000-0000-0000-00000000000A",
                sourceWing: "w", sourceRoom: "dream-room", sourceDrawerId: a,
                targetWing: "w", targetRoom: "dream-room", targetDrawerId: b,
                label: "co-recall", operationalBitmap: Tunnel.isRetiredBit,
                provenanceBitmap: Tunnel.isDreamedBit, addedBy: "dreaming-daemon", filedAt: Self.now),
                changedBy: "dreaming-daemon", now: Self.now)

            let report = try await kit.writeDreamedTunnels(
                in: handle, [gated(a, b)], limit: 10, changedBy: "dreaming-daemon",
                now: Self.now.addingTimeInterval(120))

            #expect(report.outcomes == [.revived(tunnelID: expectedID)])
            #expect(try await estate.getTunnel(id: expectedID)?.isRetired == false)
            let untouched = expectedID == smaller.id ? larger : smaller
            #expect(try await estate.getTunnel(id: untouched.id) == untouched)
            #expect(try await estate.getTunnel(id: untouched.id)?.isRetired == true)
            #expect(try await tunnels(for: a, b, in: estate).count == 2)
        }
    }
}
