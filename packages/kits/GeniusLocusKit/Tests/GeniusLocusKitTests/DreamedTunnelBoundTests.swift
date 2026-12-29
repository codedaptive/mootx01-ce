import Testing
import Foundation
import LocusKit
@testable import GeniusLocusKit

/// R-284: the GeniusLocusKit dream sink counts creates and revivals against
/// one bound per call. The entry point is
/// `writeDreamedTunnels(in:_:limit:changedBy:now:)`, the GLK method
/// NeuronKit's `EstateDreamingSink` calls for the dreaming daemon.
/// Twin of `rust/tests/dreamed_tunnel_sink_tests.rs`.
@Suite("GLK dream sink: bound (R-284)")
struct DreamedTunnelBoundTests: DreamedTunnelSinkSuite {

    // Gate 5: the bound counts creates and revivals together. With a limit of
    // two, a revival and a create are written and the third write is refused.
    @Test("the bound counts both creates and revivals")
    func boundCountsCreatesAndRevivals() async throws {
        let (kit, handle, estate) = try await openEstate()
        let a = try await drawer(kit, handle, "alpha")
        let b = try await drawer(kit, handle, "beta")
        let c = try await drawer(kit, handle, "gamma")
        let d = try await drawer(kit, handle, "delta")
        let retired = UUID()
        _ = try await kit.writeDreamedTunnels(
            in: handle, [gated(a, b, id: retired)], limit: 10, changedBy: "dreaming-daemon", now: Self.now)
        try await kit.retireTunnel(
            in: handle, id: retired.uuidString, changedBy: "dreaming-daemon", now: Self.now)
        let created = UUID()

        let report = try await kit.writeDreamedTunnels(
            in: handle, [gated(a, b), gated(a, c, id: created), gated(a, d)],
            limit: 2, changedBy: "dreaming-daemon", now: Self.now)

        #expect(report.outcomes == [
            .revived(tunnelID: retired.uuidString),
            .created(tunnelID: created.uuidString),
            .boundReached,
        ])
        let revivedPair = try await tunnels(for: a, b, in: estate)
        #expect(revivedPair.map(\.id) == [retired.uuidString])
        #expect(revivedPair.first?.isRetired == false)
        #expect(try await tunnels(for: a, c, in: estate).map(\.id) == [created.uuidString])
        #expect(try await tunnels(for: a, d, in: estate).isEmpty)
    }
}
